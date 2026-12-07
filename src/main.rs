//! Peek Run: a little side-scroller. Peek, a pixel-art cat girl, runs to the right through a level that never ends: hills and pits made as she
//! goes, critters to hop over (or land on), and fish to eat.
//!
//! Keys: Left / Right (or A / D) run, Space (or Up, W, Z) jumps, higher the longer it is held; X (or F, or a click) bites, as a shark; P (or Esc)
//! pauses, M mutes, R starts over, Enter starts, Q closes. A game controller works too: the stick or the cross, A to jump,
//! Start to play.
//!
//! It is one program with everything inside it: her pictures, the typeface and the songs. What it keeps (the best score,
//! easy mode) is in ~/.local/share/peekrun/peekrun.json.
//!
//!   peekrun                                     the game
//!   peekrun --shot FILE [--at S] [--size WxH]   a test's: a picture of the game after S seconds, drawn off the screen, with no window and no sound
//!   peekrun --bench [N]                         a test's: how long N frames take to make ready
//!   $PEEK_DEMO=0..9, $PEEK_LAND=0..5            a test's: the game plays itself, in that land (see game.rs)

mod audio;
mod canvas;
mod fx;
mod game;
mod gfx;
mod atlas;
mod pixfont;
mod scene;
mod text;
mod world;

use game::{Ev, Game, Hands, Pad};
use scene::{Scene, Zone};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{CursorIcon, ResizeDirection, Window, WindowId};

fn data_dir(app: &str) -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share"));
    base.join(app)
}

/// What is kept between runs.
struct Saved {
    best: i32,
    easy: bool,
}

fn load() -> Saved {
    let read = |p: PathBuf| std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
    let v = read(data_dir("peekrun").join("peekrun.json"));
    let Some(v) = v else { return Saved { best: 0, easy: false } };
    Saved { best: v["best"].as_f64().unwrap_or(0.0) as i32, easy: v["easy"].as_bool().unwrap_or(false) }
}

fn save(g: &Game) {
    let dir = data_dir("peekrun");
    let _ = std::fs::create_dir_all(&dir);
    let v = serde_json::json!({ "best": g.best, "easy": g.easy });
    let tmp = dir.join("peekrun.json.new");
    if std::fs::write(&tmp, serde_json::to_string_pretty(&v).unwrap_or_default()).is_ok() {
        let _ = std::fs::rename(tmp, dir.join("peekrun.json"));
    }
}

/// The game and all that goes with it, whatever it is shown on.
struct Play {
    game: Game,
    scene: Scene,
    audio: audio::Audio,
    canvas: canvas::Canvas,
    quit: bool,
}

impl Play {
    fn new(sound: bool) -> Play {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7);
        let mut game = Game::new(if sound { seed } else { 0x9e3779b97f4a7c15 });
        let scene = Scene::new();
        let saved = load();
        game.best = saved.best;
        game.easy = saved.easy;
        let mut play = Play { game, scene, audio: audio::Audio::new(sound), canvas: canvas::Canvas::new(), quit: false };
        if let Some(v) = std::env::var("PEEK_DEMO").ok().and_then(|v| v.trim().chars().next()).filter(|c| c.is_ascii_digit()) {
            play.game.demo(v);
            play.audio.muted = true;
        }
        play.audio.sync(0, true);
        play.events();
        play
    }

    /// What the game said happened goes to what shows it and what sounds it.
    fn events(&mut self) {
        for e in std::mem::take(&mut self.game.events) {
            match e {
                Ev::Snd(s) => {
                    if !self.game.muted {
                        self.audio.play(s)
                    }
                }
                Ev::Music => self.audio.sync(self.land(), true),
                Ev::Mute => self.audio.hush(self.game.muted, self.land()),
                Ev::Save => {
                    if !self.game.demo {
                        save(&self.game)
                    }
                }
                Ev::Bye => self.quit = true,
                e => self.scene.on(e),
            }
        }
        if let Some(name) = self.audio.started.take() {
            self.scene.song = name.to_owned();
            self.scene.song_t = 0.0;
        }
    }

    /// The land whose song should be playing: the meadow's on the title.
    fn land(&self) -> usize {
        if self.game.state == game::TITLE { 0 } else { self.game.bio as usize }
    }

    fn frame(&mut self, dt: f32, hands: &Hands) {
        self.audio.tick(dt);
        self.game.frame(dt, hands);
        self.events();
        self.scene.update(dt, &self.game);
    }

    fn draw(&mut self, w: f32, h: f32, scale: f32) {
        self.canvas.begin(scale);
        self.scene.draw(&mut self.canvas, w, h, &self.game);
    }
}

fn card(instance: &wgpu::Instance, surface: Option<&wgpu::Surface>) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue), String> {
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions { compatible_surface: surface, power_preference: wgpu::PowerPreference::None, force_fallback_adapter: false, ..Default::default() })).map_err(|e| format!("no graphics card to draw with: {e}"))?;
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()), ..Default::default() })).map_err(|e| format!("the graphics card gave no device: {e}"))?;
    Ok((adapter, device, queue))
}

struct Shown {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    gfx: gfx::Gfx,
}

struct App {
    play: Play,
    shown: Option<Shown>,
    held: HashSet<String>,
    pads: Option<gilrs::Gilrs>,
    pointer: (f32, f32),
    last: Instant,
    next: Instant,
    failed: Option<String>,
}

impl App {
    fn hands(&mut self) -> Hands {
        let h = |k: &str| self.held.contains(k);
        let mut hands = Hands { left: h("Left") || h("a"), right: h("Right") || h("d"), jump: h("space") || h("Up") || h("w") || h("z"), high: h("space") || h("Up") || h("w"), pad: None };
        if let Some(g) = self.pads.as_mut() {
            while g.next_event().is_some() {}
            if let Some((_, p)) = g.gamepads().next() {
                use gilrs::{Axis, Button};
                hands.pad = Some(Pad { lx: p.value(Axis::LeftStickX), left: p.is_pressed(Button::DPadLeft), right: p.is_pressed(Button::DPadRight), a: p.is_pressed(Button::South), x: p.is_pressed(Button::West) || p.is_pressed(Button::East), start: p.is_pressed(Button::Start) });
            }
        }
        hands
    }

    /// The window's edge under the pointer, to pull it bigger or smaller by.
    fn edge(&self, w: f32, h: f32) -> Option<ResizeDirection> {
        let (x, y) = self.pointer;
        let m = 6.0;
        let (l, r, t, b) = (x < m, x > w - m, y < m, y > h - m);
        Some(match (l, r, t, b) {
            (true, _, true, _) => ResizeDirection::NorthWest,
            (_, true, true, _) => ResizeDirection::NorthEast,
            (true, _, _, true) => ResizeDirection::SouthWest,
            (_, true, _, true) => ResizeDirection::SouthEast,
            (true, ..) => ResizeDirection::West,
            (_, true, ..) => ResizeDirection::East,
            (_, _, true, _) => ResizeDirection::North,
            (_, _, _, true) => ResizeDirection::South,
            _ => return None,
        })
    }

    fn size(&self) -> (f32, f32, f32) {
        let Some(s) = &self.shown else { return (920.0, 584.0, 1.0) };
        let scale = s.window.scale_factor() as f32;
        (s.config.width as f32 / scale, s.config.height as f32 / scale, scale)
    }

    fn redraw(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32().min(0.05);
        self.last = now;
        let hands = self.hands();
        self.play.frame(dt, &hands);
        let (w, h, scale) = self.size();
        self.play.draw(w, h, scale);
        let Some(s) = self.shown.as_mut() else { return };
        let frame = match s.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                s.surface.configure(&s.gfx.device, &s.config);
                return;
            }
            _ => return,
        };
        let view = frame.texture.create_view(&Default::default());
        s.gfx.render(&self.play.canvas, &view, s.config.width, s.config.height, self.play.scene.time, scale);
        s.window.pre_present_notify();
        s.gfx.queue.present(frame);
    }

    fn press(&mut self, el: &ActiveEventLoop) {
        let (w, h, _) = self.size();
        if let (Some(dir), Some(s)) = (self.edge(w, h), &self.shown) {
            let _ = s.window.drag_resize_window(dir);
            return;
        }
        let zone = self.play.scene.zone_at(self.pointer.0, self.pointer.1, w, h, &self.play.game);
        self.play.scene.pressed = zone;
        match zone {
            Some(Zone::Close) => el.exit(),
            Some(Zone::Move) => {
                if let Some(s) = &self.shown {
                    let _ = s.window.drag_window();
                }
            }
            Some(Zone::Go) => self.play.game.go(),
            Some(Zone::Easy) => self.play.game.toggle_easy(),
            Some(Zone::View) => self.play.game.bite(),
            None => {}
        }
        self.play.events();
    }

    fn key(&mut self, name: String, down: bool, repeat: bool) {
        if !down {
            self.held.remove(&name);
            return;
        }
        self.held.insert(name.clone());
        if repeat {
            return;
        }
        self.play.game.key_down(&name);
        self.play.events();
    }
}

/// A key's name as X names it: a letter in lower case, `space`, `Return`, `Left`…
fn key_name(k: &Key) -> Option<String> {
    Some(match k {
        Key::Named(NamedKey::Space) => "space".into(),
        Key::Named(NamedKey::Enter) => "Return".into(),
        Key::Named(NamedKey::Escape) => "Escape".into(),
        Key::Named(NamedKey::ArrowLeft) => "Left".into(),
        Key::Named(NamedKey::ArrowRight) => "Right".into(),
        Key::Named(NamedKey::ArrowUp) => "Up".into(),
        Key::Named(NamedKey::ArrowDown) => "Down".into(),
        Key::Character(s) if s.as_str() == " " => "space".into(),
        Key::Character(s) if s.chars().count() == 1 => s.to_lowercase(),
        _ => return None,
    })
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.shown.is_some() {
            return;
        }
        #[allow(unused_mut)]
        let mut attrs = Window::default_attributes().with_title("Peek Run").with_inner_size(LogicalSize::new(920.0, 584.0)).with_min_inner_size(LogicalSize::new(520.0, 344.0)).with_decorations(false).with_transparent(true);
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            use winit::platform::wayland::WindowAttributesExtWayland;
            attrs = WindowAttributesExtWayland::with_name(attrs, "peekrun", "peekrun");
            use winit::platform::x11::WindowAttributesExtX11;
            attrs = WindowAttributesExtX11::with_name(attrs, "peekrun", "peekrun");
        }
        let made = (|| -> Result<Shown, String> {
            let window = Arc::new(el.create_window(attrs).map_err(|e| format!("no window: {e}"))?);
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(el.owned_display_handle())));
            let surface = instance.create_surface(window.clone()).map_err(|e| format!("nothing to draw the window on: {e}"))?;
            let (adapter, device, queue) = card(&instance, Some(&surface))?;
            let caps = surface.get_capabilities(&adapter);
            // colours are blended as they are written (not as light): not a format that turns them to light and back
            // (eight bits a colour, plain: a deeper format is shown as light, which washes everything out)
            let format = [wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureFormat::Rgba8Unorm].into_iter().find(|f| caps.formats.contains(f)).or(caps.formats.iter().copied().find(|f| !f.is_srgb())).or(caps.formats.first().copied()).ok_or("the window can be drawn on in no format")?;
            let alpha = [wgpu::CompositeAlphaMode::PreMultiplied, wgpu::CompositeAlphaMode::Opaque].into_iter().find(|a| caps.alpha_modes.contains(a)).unwrap_or(caps.alpha_modes[0]);
            // the newest frame, never a wait for the screen: winit asks for frames as the screen takes them
            let present_mode = [wgpu::PresentMode::Mailbox, wgpu::PresentMode::Fifo].into_iter().find(|m| caps.present_modes.contains(m)).unwrap_or(wgpu::PresentMode::Fifo);
            let size = window.inner_size();
            let config = wgpu::SurfaceConfiguration { usage: wgpu::TextureUsages::RENDER_ATTACHMENT, format, width: size.width.max(1), height: size.height.max(1), present_mode, desired_maximum_frame_latency: 2, alpha_mode: alpha, view_formats: vec![], color_space: wgpu::SurfaceColorSpace::Srgb };
            surface.configure(&device, &config);
            Ok(Shown { window, surface, config, gfx: gfx::Gfx::new(device, queue, format) })
        })();
        match made {
            Ok(s) => {
                s.window.request_redraw();
                self.shown = Some(s);
                self.last = Instant::now();
            }
            Err(e) => {
                self.failed = Some(e);
                el.exit();
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(size) => {
                if let Some(s) = self.shown.as_mut() {
                    s.config.width = size.width.max(1);
                    s.config.height = size.height.max(1);
                    s.surface.configure(&s.gfx.device, &s.config);
                    s.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                self.redraw();
                if self.play.quit {
                    el.exit();
                }
            }
            WindowEvent::Focused(on) => {
                if !on {
                    self.held.clear();
                    self.play.game.pause();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let Some(name) = key_name(&event.logical_key) {
                    self.key(name, event.state == ElementState::Pressed, event.repeat);
                }
                if self.play.quit {
                    el.exit();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let (w, h, scale) = self.size();
                let PhysicalPosition { x, y } = position;
                self.pointer = (x as f32 / scale, y as f32 / scale);
                let zone = self.play.scene.zone_at(self.pointer.0, self.pointer.1, w, h, &self.play.game);
                self.play.scene.hot = zone;
                if let Some(s) = &self.shown {
                    s.window.set_cursor(match (self.edge(w, h), zone) {
                        (Some(d), _) => match d {
                            ResizeDirection::East | ResizeDirection::West => CursorIcon::EwResize,
                            ResizeDirection::North | ResizeDirection::South => CursorIcon::NsResize,
                            ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::NwseResize,
                            _ => CursorIcon::NeswResize,
                        },
                        (_, Some(Zone::Close | Zone::Go | Zone::Easy)) => CursorIcon::Pointer,
                        _ => CursorIcon::Default,
                    });
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.play.scene.hot = None;
                self.pointer = (-1e4, -1e4);
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                if state == ElementState::Pressed {
                    self.press(el);
                } else {
                    self.play.scene.pressed = None;
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let Some(s) = &self.shown else { return };
        // as often as the screen shows a frame while something moves (winit keeps to the screen's pace where the system says it); a paused
        // game, twenty times a second
        let hz = s.window.current_monitor().and_then(|m| m.refresh_rate_millihertz()).map_or(60.0, |m| m as f32 / 1000.0).clamp(30.0, 360.0);
        let every = if self.play.scene.lively(&self.play.game) { 1.0 / hz } else { 1.0 / 20.0 };
        let now = Instant::now();
        if now >= self.next {
            self.next = (self.next + Duration::from_secs_f32(every)).max(now + Duration::from_secs_f32(every * 0.5));
            s.window.request_redraw();
        }
        el.set_control_flow(ControlFlow::WaitUntil(self.next));
    }
}

fn arg_after(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

/// A test's: the game drawn off the screen, with no window and no sound.
fn headless(args: &[String]) -> Result<(), String> {
    let (w, h) = arg_after(args, "--size").and_then(|s| s.split_once('x').and_then(|(a, b)| Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?)))).unwrap_or((920, 584));
    let scale = arg_after(args, "--scale").and_then(|s| s.parse::<f32>().ok()).unwrap_or(1.0);
    let mut play = Play::new(false);
    let hands = Hands::default();
    if let Some(n) = args.iter().position(|a| a == "--bench") {
        let n = args.get(n + 1).and_then(|s| s.parse::<u32>().ok()).unwrap_or(600);
        let (mut made, mut most) = (Duration::ZERO, Duration::ZERO);
        for _ in 0..n {
            play.frame(1.0 / 60.0, &hands);
            let t = Instant::now();
            play.draw(w as f32 / scale, h as f32 / scale, scale);
            made += t.elapsed();
            most = most.max(t.elapsed());
        }
        println!("peek run · {n} frames: {:.2} ms a frame to make ready ({:.2} at most), {} corners and {} draws in the last, {} m run", made.as_secs_f64() * 1000.0 / n as f64, most.as_secs_f64() * 1000.0, play.canvas.verts.len(), play.canvas.cmds.len(), play.game.dist());
        return Ok(());
    }
    let path = arg_after(args, "--shot").ok_or("--shot wants a file to write")?;
    let at = arg_after(args, "--at").and_then(|s| s.parse::<f32>().ok()).unwrap_or(1.0);
    let mut t = 0.0;
    while t < at {
        play.frame(1.0 / 60.0, &hands);
        // (made ready each frame, as on the screen: what is in the air is as old as it would be there)
        play.draw(w as f32 / scale, h as f32 / scale, scale);
        t += 1.0 / 60.0;
    }
    play.draw(w as f32 / scale, h as f32 / scale, scale);
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let (_, device, queue) = card(&instance, None)?;
    let mut gfx = gfx::Gfx::new(device, queue, wgpu::TextureFormat::Rgba8Unorm);
    gfx.shot(&play.canvas, w, h, play.scene.time, scale, &path)?;
    println!("peek run · {path}: {w}×{h} after {at} s ({} m run, {} fish)", play.game.dist(), play.game.fish_n);
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("Peek Run: an endless run, for fish.\n\n  peekrun                                     the game\n  peekrun --shot FILE [--at S] [--size WxH]   a picture of it after S seconds, drawn off the screen\n  peekrun --bench [N]                         how long N frames take to make ready\n\nKeys: Left/Right or A/D run · Space, Up, W or Z jump (hold it to jump higher) · X, F or a click bite, as a shark\n      P or Esc pause · R start over · M sound · Enter start · Q close");
        return;
    }
    if args.iter().any(|a| a == "--shot" || a == "--bench") {
        if let Err(e) = headless(&args) {
            eprintln!("peek run · {e}");
            std::process::exit(1);
        }
        return;
    }
    let el = match EventLoop::new() {
        Ok(el) => el,
        Err(e) => {
            eprintln!("peek run · no display to open a window on: {e}");
            std::process::exit(1);
        }
    };
    let play = Play::new(true);
    let mut app = App { play, shown: None, held: HashSet::new(), pads: gilrs::Gilrs::new().ok(), pointer: (-1e4, -1e4), last: Instant::now(), next: Instant::now(), failed: None };
    let ran = el.run_app(&mut app);
    if let Some(e) = app.failed {
        eprintln!("peek run · {e}");
        std::process::exit(1);
    }
    if let Err(e) = ran {
        eprintln!("peek run · {e}");
        std::process::exit(1);
    }
}
