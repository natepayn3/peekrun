//! Peek Run: a little side-scroller. Peek, a pixel-art cat girl, runs to the right through a level that never ends: hills and pits made as she
//! goes, critters to hop over (or land on), and fish to eat.
//!
//! Keys: Left / Right (or A / D) run, Space (or Up, W, Z) jumps, higher the longer it is held; Down (or S) drops through a ledge;
//! X (or F, J, or a click) bites, as a shark (or swings the dragon's bone; Akane: slashes); P (or Esc) pauses, M mutes, R starts over, Enter starts, Q closes. A game controller works too: the stick or the cross, A to jump,
//! X or B to bite, Start to play.
//!
//! It is one program with everything inside it: her pictures, the typeface and the songs. What it keeps (the best score,
//! easy mode, whether the dragon has been beaten and who runs) is in ~/.local/share/peekrun/peekrun.json.
//!
//!   peekrun                                     the game
//!   peekrun --shot FILE [--at S] [--size WxH]   a test's: a picture of the game after S seconds, drawn off the screen, with no window and no sound
//!   peekrun --bench [N]                         a test's: how long N frames take to make ready
//!   $PEEK_DEMO=0..9|b|e|f|n, $PEEK_LAND=0..5        a test's: the game plays itself, in that land (see game.rs)
//!   $PEEK_WHO=0|1                               a test's: who runs (1: Akane, as if the dragon had been beaten); nothing of it is kept
//!
//! It runs in a browser too (web/build.sh makes the page): the page is its window, what it keeps is the browser's, each song is fetched
//! when it is first wanted, and where fingers play, what they press is drawn over the view. There the tests are in the page's address:
//! ?demo=0..9|b|e|f|n&land=0..5, ?touch (or $PEEK_TOUCH) to show what fingers press without one, ?fps to write how fast it is drawn, ?quiet for no sound at all.

mod audio;
mod canvas;
mod fx;
mod game;
mod gfx;
mod atlas;
mod pieces;
mod pixfont;
mod scene;
mod text;
mod world;

use game::{Ev, Game, Hands, Pad};
use scene::{Scene, Zone};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use web_time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, NamedKey};
use winit::window::{CursorIcon, ResizeDirection, Window, WindowId};

const WEB: bool = cfg!(target_arch = "wasm32");

#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
#[cfg(not(target_arch = "wasm32"))]
fn data_dir(app: &str) -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share"));
    base.join(app)
}

/// What is kept between runs.
struct Saved {
    best: i32,
    easy: bool,
    /// The fastest the run has been won in, in seconds (0: never).
    best_time: f32,
    /// The dragon has been beaten (so there is a choice of who runs), and who was chosen: 0 Peek, 1 Akane.
    unlocked: bool,
    who: u8,
}

#[cfg(not(target_arch = "wasm32"))]
fn kept() -> Option<String> {
    std::fs::read_to_string(data_dir("peekrun").join("peekrun.json")).ok()
}
#[cfg(not(target_arch = "wasm32"))]
fn keep(text: &str) {
    let dir = data_dir("peekrun");
    let _ = std::fs::create_dir_all(&dir);
    let tmp = dir.join("peekrun.json.new");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(tmp, dir.join("peekrun.json"));
    }
}
/// (In a browser: the browser keeps it for the page.)
#[cfg(target_arch = "wasm32")]
fn kept() -> Option<String> {
    web_sys::window()?.local_storage().ok()??.get_item("peekrun").ok()?
}
#[cfg(target_arch = "wasm32")]
fn keep(text: &str) {
    if let Some(Ok(Some(st))) = web_sys::window().map(|w| w.local_storage()) {
        let _ = st.set_item("peekrun", text);
    }
}

/// A test's, said from outside: an environment variable, or in a browser a part of the page's address (?demo=3&land=2).
#[cfg(not(target_arch = "wasm32"))]
fn said(name: &str) -> Option<String> {
    std::env::var(format!("PEEK_{}", name.to_uppercase())).ok()
}
#[cfg(target_arch = "wasm32")]
fn said(name: &str) -> Option<String> {
    let q = web_sys::window()?.location().search().ok()?;
    q.trim_start_matches('?').split('&').find_map(|kv| {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        (k == name).then(|| v.to_owned())
    })
}

fn load() -> Saved {
    let Some(v) = kept().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()) else { return Saved { best: 0, easy: false, best_time: 0.0, unlocked: false, who: 0 } };
    let best_time = v["best_time"].as_f64().unwrap_or(0.0) as f32;
    // (a run won before there was anyone to unlock counts: the dragon was beaten)
    let unlocked = v["unlocked"].as_bool().unwrap_or(false) || best_time > 0.0;
    let who = if unlocked && v["who"].as_u64() == Some(1) { 1 } else { 0 };
    Saved { best: v["best"].as_f64().unwrap_or(0.0) as i32, easy: v["easy"].as_bool().unwrap_or(false), best_time, unlocked, who }
}

fn save(g: &Game) {
    keep(&serde_json::to_string_pretty(&serde_json::json!({ "best": g.best, "easy": g.easy, "best_time": g.best_time, "unlocked": g.unlocked, "who": g.who })).unwrap_or_default());
}

/// The game and all that goes with it, whatever it is shown on.
struct Play {
    game: Game,
    scene: Scene,
    audio: audio::Audio,
    canvas: canvas::Canvas,
    quit: bool,
    /// Whether what changes is kept (not in a test that says who runs).
    kept: bool,
    /// (?fps) The longest the sound has taken in a frame, since it was last asked.
    sound_took: f32,
}

impl Play {
    fn new(sound: bool) -> Play {
        let seed = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7);
        let mut game = Game::new(if sound { seed } else { 0x9e3779b97f4a7c15 });
        let scene = Scene::new();
        let saved = load();
        game.best = saved.best;
        game.easy = saved.easy;
        game.best_time = saved.best_time;
        game.unlocked = saved.unlocked;
        game.who = saved.who;
        game.nite = if game.who == 1 { 1.0 } else { 0.0 };
        let mut play = Play { game, scene, audio: audio::Audio::new(sound), canvas: canvas::Canvas::new(), quit: false, kept: true, sound_took: 0.0 };
        play.scene.bare = WEB;
        play.scene.touch = said("touch").is_some();
        play.scene.fps = said("fps").map(|_| String::new());
        // (a test's: who runs. Nothing is kept of a run it is said in.)
        let test_who = said("who").and_then(|v| v.trim().parse::<u8>().ok()).filter(|w| *w <= 1);
        if let Some(w) = test_who {
            play.game.unlocked = w == 1 || play.game.unlocked;
            play.game.who = w;
            play.game.nite = if w == 1 { 1.0 } else { 0.0 };
            play.kept = false;
        }
        if let Some(v) = said("demo").and_then(|v| v.trim().chars().next()).filter(|c| c.is_ascii_digit() || matches!(c, 'b' | 'e' | 'f' | 'n')) {
            play.game.demo(v, said("land").and_then(|l| l.trim().parse().ok()));
            play.audio.muted = true;
        }
        // (the title opens on whoever was chosen last, her painting there from the first)
        play.scene.whom.jump(play.game.who as f32, 0.0);
        play.audio.sync(play.land(), true);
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
                // (the dragon rising, and beaten: its song starts, and goes on over the card that says it is beaten)
                Ev::Rise | Ev::Victory => {
                    self.audio.sync(self.land(), false);
                    self.scene.on(e);
                }
                Ev::Mute => self.audio.hush(self.game.muted, self.land()),
                Ev::Save => {
                    if !self.game.demo && self.kept {
                        save(&self.game)
                    }
                }
                // (a page is closed by its browser, not by Q)
                Ev::Bye => self.quit = !WEB,
                e => self.scene.on(e),
            }
        }
        if let Some(name) = self.audio.started.take() {
            self.scene.song = name.to_owned();
            self.scene.song_t = 0.0;
        }
    }

    /// The song that should be playing: the meadow's on the title, the dragon's from when it rises until she goes on from its bones, and
    /// else the land's.
    fn land(&self) -> usize {
        let g = &self.game;
        let land = if g.state == game::TITLE {
            0
        } else if g.state == game::VICTORY || g.state == game::WON || g.dragon.as_ref().is_some_and(|d| (1..=3).contains(&d.phase)) {
            audio::DRAGON_SONG
        } else {
            g.bio as usize
        };
        // (the meadow, and the title with it, has a song of Akane's own when it is she who runs)
        if land == 0 && g.who == 1 { audio::AKANE_MEADOW } else { land }
    }

    fn frame(&mut self, dt: f32, hands: &Hands) {
        let t = Instant::now();
        self.audio.tick(dt);
        self.sound_took = self.sound_took.max(t.elapsed().as_secs_f32());
        self.game.frame(dt, hands);
        self.events();
        self.scene.update(dt, &self.game);
    }

    fn draw(&mut self, w: f32, h: f32, scale: f32) {
        self.canvas.begin(scale);
        self.scene.draw(&mut self.canvas, w, h, &self.game);
    }
}

async fn card(instance: &wgpu::Instance, surface: Option<&wgpu::Surface<'_>>) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue), String> {
    let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions { compatible_surface: surface, power_preference: wgpu::PowerPreference::None, force_fallback_adapter: false, ..Default::default() }).await.map_err(|e| format!("no graphics card to draw with: {e}"))?;
    // (a browser without WebGPU draws with WebGL, which can do less: what is asked of it is no more than that)
    let least = if WEB { wgpu::Limits::downlevel_webgl2_defaults() } else { wgpu::Limits::downlevel_defaults() };
    let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor { required_limits: least.using_resolution(adapter.limits()), ..Default::default() }).await.map_err(|e| format!("the graphics card gave no device: {e}"))?;
    Ok((adapter, device, queue))
}

struct Shown {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    gfx: gfx::Gfx,
    /// What it is drawn with (a test's, shown with ?fps).
    drawn_with: String,
}

/// How many pixels the window is drawn at. As many as it has; but a page on a phone, with three real pixels to each of its own, is drawn
/// at two and shown bigger: the view is pixel graphics, which lose nothing by it, and it is less than half the work.
fn drawn(window: &Window, size: winit::dpi::PhysicalSize<u32>) -> (u32, u32) {
    let k = if WEB { (2.0 / window.scale_factor()).min(1.0) } else { 1.0 };
    (((size.width as f64 * k).round() as u32).max(1), ((size.height as f64 * k).round() as u32).max(1))
}

/// What the window is drawn on, made ready. (A browser cannot be waited on: there it comes later, see `resumed`.)
async fn make(window: Arc<Window>, desc: wgpu::InstanceDescriptor) -> Result<Shown, String> {
    let instance = wgpu::util::new_instance_with_webgpu_detection(desc).await;
    let surface = instance.create_surface(window.clone()).map_err(|e| format!("nothing to draw the window on: {e}"))?;
    let (adapter, device, queue) = card(&instance, Some(&surface)).await?;
    let caps = surface.get_capabilities(&adapter);
    // colours are blended as they are written (not as light): not a format that turns them to light and back
    // (eight bits a colour, plain: a deeper format is shown as light, which washes everything out)
    // (a browser says which of the two it would rather have, first: the other costs it a copy of every frame)
    let plain = [wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureFormat::Rgba8Unorm];
    let format = caps.formats.iter().copied().find(|f| WEB && plain.contains(f)).or(plain.into_iter().find(|f| caps.formats.contains(f))).or(caps.formats.iter().copied().find(|f| !f.is_srgb())).or(caps.formats.first().copied()).ok_or("the window can be drawn on in no format")?;
    let wanted = if WEB { [wgpu::CompositeAlphaMode::Opaque, wgpu::CompositeAlphaMode::PreMultiplied] } else { [wgpu::CompositeAlphaMode::PreMultiplied, wgpu::CompositeAlphaMode::Opaque] };
    let alpha = wanted.into_iter().find(|a| caps.alpha_modes.contains(a)).unwrap_or(caps.alpha_modes[0]);
    // the newest frame, never a wait for the screen: winit asks for frames as the screen takes them
    let present_mode = [wgpu::PresentMode::Mailbox, wgpu::PresentMode::Fifo].into_iter().find(|m| caps.present_modes.contains(m)).unwrap_or(wgpu::PresentMode::Fifo);
    let (width, height) = drawn(&window, window.inner_size());
    let config = wgpu::SurfaceConfiguration { usage: wgpu::TextureUsages::RENDER_ATTACHMENT, format, width, height, present_mode, desired_maximum_frame_latency: 2, alpha_mode: alpha, view_formats: vec![], color_space: wgpu::SurfaceColorSpace::Srgb };
    surface.configure(&device, &config);
    // (a phone's pixels are too small to see the edges of: one sample each is enough there, and a quarter of the work)
    let samples = if WEB && window.scale_factor() >= 2.0 { 1 } else { 4 };
    let drawn_with = format!("{:?}", adapter.get_info().backend);
    Ok(Shown { window, surface, config, gfx: gfx::Gfx::new(device, queue, format, samples), drawn_with })
}

struct App {
    play: Play,
    shown: Option<Shown>,
    /// The window is being made ready (a browser's is, for a moment): it is put here when it is, and the loop is woken.
    making: Rc<RefCell<Option<Result<Shown, String>>>>,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    wake: EventLoopProxy<()>,
    asked: bool,
    held: HashSet<String>,
    /// The fingers on it, and where each is.
    fingers: HashMap<u64, (f32, f32)>,
    /// How long the last frames each took (?fps).
    times: Vec<f32>,
    /// And how long the game's own work in each took: what is left of a long frame is the browser's.
    work: Vec<f32>,
    card_took: f32,
    /// (In a browser.) How far apart the last frames were called for, and how much time the steps taken have not yet covered.
    recent: Vec<f32>,
    debt: f32,
    pads: Option<gilrs::Gilrs>,
    pointer: (f32, f32),
    last: Instant,
    next: Instant,
    failed: Option<String>,
}

impl App {
    fn hands(&mut self) -> Hands {
        let h = |k: &str| self.held.contains(k);
        let mut hands = Hands { left: h("Left") || h("a"), right: h("Right") || h("d"), jump: h("space") || h("Up") || h("w") || h("z"), high: h("space") || h("Up") || h("w"), down: h("Down") || h("s"), pad: None };
        // what the fingers hold, where each is now: a thumb slid from one arrow to the other turns her round
        let (w, hh, _) = self.size();
        let mut on = [false; 4];
        if self.play.game.state == game::PLAY {
            for &(x, y) in self.fingers.values() {
                match self.play.scene.pad_at(x, y, w, hh, &self.play.game) {
                    Some(scene::Pad::Left) => on[0] = true,
                    Some(scene::Pad::Right) => on[1] = true,
                    Some(scene::Pad::Up) => (on[0], hands.high) = (true, true),
                    Some(scene::Pad::Down) => (on[1], hands.down) = (true, true),
                    Some(scene::Pad::Jump) => on[2] = true,
                    Some(scene::Pad::Bite) => on[3] = true,
                    _ => {}
                }
            }
        }
        if !self.play.game.airborne() {
            hands.left |= on[0];
            hands.right |= on[1];
        }
        self.play.scene.held = on;
        hands.jump |= on[2];
        hands.high |= on[2];
        if let Some(g) = self.pads.as_mut() {
            while g.next_event().is_some() {}
            if let Some((_, p)) = g.gamepads().next() {
                use gilrs::{Axis, Button};
                hands.pad = Some(Pad { lx: p.value(Axis::LeftStickX), ly: p.value(Axis::LeftStickY), up: p.is_pressed(Button::DPadUp), left: p.is_pressed(Button::DPadLeft), right: p.is_pressed(Button::DPadRight), a: p.is_pressed(Button::South), x: p.is_pressed(Button::West) || p.is_pressed(Button::East), down: p.is_pressed(Button::DPadDown) || p.value(Axis::LeftStickY) < -0.6, start: p.is_pressed(Button::Start) });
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
        // (a page: as big as the canvas is on it, whatever it is drawn at; a browser's own word for how many real pixels that is can be wrong)
        #[cfg(target_arch = "wasm32")]
        {
            use winit::platform::web::WindowExtWebSys;
            if let Some(c) = s.window.canvas().filter(|c| c.client_width() > 0 && c.client_height() > 0) {
                let (w, h) = (c.client_width() as f32, c.client_height() as f32);
                return (w, h, s.config.width as f32 / w);
            }
        }
        let scale = s.window.scale_factor() as f32;
        (s.config.width as f32 / scale, s.config.height as f32 / scale, scale)
    }

    /// How many of the pixels the pointer is told in are one of the window's own.
    fn told(&self) -> f32 {
        self.shown.as_ref().map_or(1.0, |s| s.window.scale_factor() as f32)
    }

    fn redraw(&mut self) {
        let now = Instant::now();
        let real = (now - self.last).as_secs_f32();
        self.last = now;
        // A browser calls for a frame a little early or late (a phone, now and then a whole frame late and then the next one at once),
        // but shows each for the same time: a step as long as the calls were apart would move her unevenly, a jump and then a stop.
        // So the step is the screen's own frame, as the calls of the last half second have it, every time; the time that leaves
        // over is kept, and made up only when it comes to more than a frame and a half (frames really were missed).
        let dt = if WEB {
            self.recent.push(real);
            if self.recent.len() > 31 {
                self.recent.remove(0);
            }
            let mut sorted = self.recent.clone();
            sorted.sort_by(|a, b| a.total_cmp(b));
            let usual = sorted[sorted.len() / 2];
            match [1.0 / 120.0, 1.0 / 90.0, 1.0 / 60.0, 1.0 / 30.0].into_iter().find(|f| (usual - f).abs() < f * 0.22) {
                Some(step) if real < 0.25 => {
                    self.debt += real;
                    let mut dt = step;
                    while self.debt - dt > step * 1.5 {
                        dt += step;
                    }
                    self.debt = (self.debt - dt).max(-step);
                    dt
                }
                _ => {
                    self.debt = 0.0;
                    real
                }
            }
        } else {
            real
        }
        .min(0.05);
        // (a test's, ?fps: how many frames a second, the longest of the last sixty, and what draws them)
        if self.play.scene.fps.is_some() {
            self.times.push(real);
            if self.times.len() >= 60 {
                let (sum, worst) = (self.times.iter().sum::<f32>(), self.times.iter().cloned().fold(0.0, f32::max));
                let (with, px) = self.shown.as_ref().map_or((String::new(), (0, 0)), |s| (s.drawn_with.clone(), (s.config.width, s.config.height)));
                let own = self.work.iter().cloned().fold(0.0, f32::max);
                let long = self.times.iter().filter(|t| **t > 0.025).count();
                let short = self.times.iter().filter(|t| **t < 0.009).count();
                let sound = std::mem::take(&mut self.play.sound_took);
                let card = std::mem::take(&mut self.card_took);
                let text = format!("{:.0} fps   worst {:.0} ms   {long} long {short} short\ngame {:.0} ms   sound {:.0} ms   card {:.0} ms\n{with} {}x{} {} {}", 60.0 / sum, worst * 1000.0, own * 1000.0, sound * 1000.0, card * 1000.0, px.0, px.1, self.play.audio.how(), heard_how());
                if self.play.scene.fps.is_some() {
                    self.play.scene.fps = Some(text);
                }
                self.times.clear();
                self.work.clear();
            }
        }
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
        let t = Instant::now();
        let view = frame.texture.create_view(&Default::default());
        s.gfx.render(&self.play.canvas, &view, s.config.width, s.config.height, self.play.scene.time, scale);
        s.window.pre_present_notify();
        s.gfx.queue.present(frame);
        self.card_took = self.card_took.max(t.elapsed().as_secs_f32());
        self.work.push(now.elapsed().as_secs_f32());
    }

    /// A browser lets a page be heard only once it has been pressed: this is that moment.
    fn heard(&mut self) {
        if self.play.audio.wake() && !self.play.game.muted {
            self.play.audio.sync(self.play.land(), true);
            self.play.events();
        }
    }

    /// The window is ready, or could not be made.
    fn made(&mut self, el: &ActiveEventLoop) {
        match self.making.borrow_mut().take() {
            Some(Ok(s)) => {
                #[cfg(target_arch = "wasm32")]
                note(None);
                s.window.request_redraw();
                self.shown = Some(s);
                self.last = Instant::now();
            }
            Some(Err(e)) => {
                self.failed = Some(e);
                el.exit();
            }
            None => {}
        }
    }

    /// A finger came down.
    fn finger(&mut self, _id: u64, x: f32, y: f32, el: &ActiveEventLoop) {
        let (w, h, _) = self.size();
        self.play.scene.touch = true;
        self.play.scene.hot = None;
        match self.play.scene.pad_at(x, y, w, h, &self.play.game) {
            Some(scene::Pad::Sound) => self.play.game.key_down("m"),
            Some(scene::Pad::Pause) => self.play.game.pause(),
            Some(scene::Pad::Bite) => self.play.game.act(),
            Some(scene::Pad::Jump) => self.play.game.key_down("space"),
            Some(scene::Pad::Left | scene::Pad::Right | scene::Pad::Up | scene::Pad::Down) => {}
            None => {
                self.pointer = (x, y);
                self.press(el);
            }
        }
        self.play.events();
    }

    fn press(&mut self, el: &ActiveEventLoop) {
        let (w, h, _) = self.size();
        if let (false, Some(dir), Some(s)) = (WEB, self.edge(w, h), &self.shown) {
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
            Some(Zone::Who(w)) => self.play.game.pick(w),
            Some(Zone::View) => self.play.game.act(),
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
        if self.shown.is_some() || self.asked {
            return;
        }
        self.asked = true;
        #[allow(unused_mut)]
        let mut attrs = Window::default_attributes().with_title("Peek Run");
        #[cfg(not(target_arch = "wasm32"))]
        {
            use winit::dpi::LogicalSize;
            attrs = attrs.with_inner_size(LogicalSize::new(920.0, 584.0)).with_min_inner_size(LogicalSize::new(520.0, 344.0)).with_decorations(false).with_transparent(true);
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            use winit::platform::wayland::WindowAttributesExtWayland;
            attrs = WindowAttributesExtWayland::with_name(attrs, "peekrun", "peekrun");
            use winit::platform::x11::WindowAttributesExtX11;
            attrs = WindowAttributesExtX11::with_name(attrs, "peekrun", "peekrun");
        }
        // (a page: the window is the page's canvas, as big as the page makes it)
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            use winit::platform::web::WindowAttributesExtWebSys;
            let canvas = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id("peekrun")).and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok());
            attrs = attrs.with_canvas(canvas).with_append(true);
        }
        let window = match el.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                self.failed = Some(format!("no window: {e}"));
                return el.exit();
            }
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let desc = wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(el.owned_display_handle()));
            *self.making.borrow_mut() = Some(pollster::block_on(make(window, desc)));
            self.made(el);
        }
        #[cfg(target_arch = "wasm32")]
        {
            let (slot, wake) = (self.making.clone(), self.wake.clone());
            wasm_bindgen_futures::spawn_local(async move {
                let made = make(window, wgpu::InstanceDescriptor::new_without_display_handle()).await;
                if let Err(e) = &made {
                    said_wrong(e);
                }
                *slot.borrow_mut() = Some(made);
                let _ = wake.send_event(());
            });
        }
    }

    fn user_event(&mut self, el: &ActiveEventLoop, _: ()) {
        self.made(el);
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(size) => {
                if let Some(s) = self.shown.as_mut() {
                    (s.config.width, s.config.height) = drawn(&s.window, size);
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
                    self.fingers.clear();
                    self.play.game.pause();
                    self.play.events();
                }
            }
            WindowEvent::Occluded(true) => {
                self.held.clear();
                self.fingers.clear();
                self.play.game.pause();
                self.play.events();
            }
            WindowEvent::Touch(t) => {
                let scale = self.told();
                let at = (t.location.x as f32 / scale, t.location.y as f32 / scale);
                match t.phase {
                    TouchPhase::Started => {
                        self.fingers.insert(t.id, at);
                        self.finger(t.id, at.0, at.1, el);
                    }
                    TouchPhase::Moved => {
                        self.fingers.insert(t.id, at);
                    }
                    TouchPhase::Ended | TouchPhase::Cancelled => {
                        self.fingers.remove(&t.id);
                        self.play.scene.pressed = None;
                        self.heard();
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed {
                    self.heard();
                }
                if let Some(name) = key_name(&event.logical_key) {
                    self.key(name, event.state == ElementState::Pressed, event.repeat);
                }
                if self.play.quit {
                    el.exit();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let ((w, h, _), scale) = (self.size(), self.told());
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
                        (_, Some(Zone::Close | Zone::Go | Zone::Easy | Zone::Who(_))) => CursorIcon::Pointer,
                        _ => CursorIcon::Default,
                    });
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.play.scene.hot = None;
                self.pointer = (-1e4, -1e4);
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                self.heard();
                if state == ElementState::Pressed {
                    self.press(el);
                } else {
                    self.play.scene.pressed = None;
                }
            }
            _ => {}
        }
    }

    /// The game is closing, whichever way (Q, the cross, the window's own close): the score of the run it leaves is kept.
    fn exiting(&mut self, _el: &ActiveEventLoop) {
        self.play.game.keep_best();
        self.play.events();
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let Some(s) = &self.shown else { return };
        // (a page: the browser says when each frame is wanted)
        if WEB {
            s.window.request_redraw();
            return el.set_control_flow(ControlFlow::Wait);
        }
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

#[cfg(not(target_arch = "wasm32"))]
fn arg_after(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

/// A test's: the game drawn off the screen, with no window and no sound.
#[cfg(not(target_arch = "wasm32"))]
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
    let (_, device, queue) = pollster::block_on(card(&instance, None))?;
    let mut gfx = gfx::Gfx::new(device, queue, wgpu::TextureFormat::Rgba8Unorm, 4);
    gfx.shot(&play.canvas, w, h, play.scene.time, scale, &path)?;
    println!("peek run · {path}: {w}×{h} after {at} s ({} m run, {} fish)", play.game.dist(), play.game.fish_n);
    Ok(())
}

/// (?fps) How the page is letting itself be heard.
#[cfg(target_arch = "wasm32")]
fn heard_how() -> String {
    js_sys::eval("window.peekHush ? window.peekHush() : ''").ok().and_then(|v| v.as_string()).unwrap_or_default()
}
#[cfg(not(target_arch = "wasm32"))]
fn heard_how() -> String {
    String::new()
}

/// Something went wrong where there is nothing to print on: the browser's console has it.
#[cfg(target_arch = "wasm32")]
fn said_wrong(e: &str) {
    note(Some(&format!("Peek Run could not start: {e}")));
}
/// The line the page shows while the game is not there yet: other words in it, or none (it goes).
#[cfg(target_arch = "wasm32")]
fn note(text: Option<&str>) {
    let Some(el) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id("note")) else { return };
    match text {
        Some(t) => el.set_text_content(Some(t)),
        None => el.remove(),
    }
}

fn app(el: &EventLoop<()>) -> App {
    App { play: Play::new(!WEB || said("quiet").is_none()), shown: None, making: Rc::new(RefCell::new(None)), wake: el.create_proxy(), asked: false, held: HashSet::new(), fingers: HashMap::new(), times: Vec::new(), work: Vec::new(), card_took: 0.0, recent: Vec::new(), debt: 0.0, pads: gilrs::Gilrs::new().ok(), pointer: (-1e4, -1e4), last: Instant::now(), next: Instant::now(), failed: None }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use winit::platform::web::EventLoopExtWebSys;
    console_error_panic_hook::set_once();
    let el = EventLoop::new().expect("the page's own loop");
    let app = app(&el);
    el.spawn_app(app);
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("Peek Run: an endless run, for fish.\n\n  peekrun                                     the game\n  peekrun --shot FILE [--at S] [--size WxH]   a picture of it after S seconds, drawn off the screen\n  peekrun --bench [N]                         how long N frames take to make ready\n\nKeys: Left/Right or A/D run · Space, Up, W or Z jump (hold it to jump higher) · Down or S drop through a ledge · X, F, J or a click bite, as a shark (or swing the bone, at the dragon; Akane: slash)\n      P or Esc pause · R start over · M sound · Enter start · Q close");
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
    let mut app = app(&el);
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
