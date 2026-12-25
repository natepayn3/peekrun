//! What is heard: tones made on the spot, and her music: a song for each land, and one for the fight with the Bone Dragon, which come
//! inside the program.
//!
//! What plays: the meadow's song as soon as the game is opened, and then coming into a land starts its song, once: if it ends before the land
//! does, there is silence until the next land. A pause, the end of a run and a new run in the same land leave what is playing alone (a new run
//! starts the land's song again only if it had ended). M silences it with the rest. One song gives way to another by a fade: the one playing
//! goes quiet over a second and a half, then the new one starts and comes in over as long.

use crate::game::Snd;
#[cfg(not(target_arch = "wasm32"))]
use rodio::{OutputStream, OutputStreamBuilder};
use rodio::{Sink, Source};
use std::io::Cursor;
use std::time::Duration;

const RATE: u32 = 44100;
/// The lands' songs, then the dragon's (`DRAGON_SONG`), then the meadow's when it is Akane who runs (`AKANE_MEADOW`: the other lands' are
/// the same for both).
const NAMES: [&str; 8] = ["Meadow", "Ice", "Desert", "Lava Cave", "Neon City", "The Barrens", "Temporal Flow", "Dark Sky"];
pub const DRAGON_SONG: usize = 6;
pub const AKANE_MEADOW: usize = 7;
/// The songs come inside the program; in a browser they are beside the page, and each is fetched when it is first wanted.
#[cfg(not(target_arch = "wasm32"))]
static SONGS: [&[u8]; 8] = [
    include_bytes!("../assets/songs/Meadow.ogg"),
    include_bytes!("../assets/songs/Ice.ogg"),
    include_bytes!("../assets/songs/Desert.ogg"),
    include_bytes!("../assets/songs/Lava Cave.ogg"),
    include_bytes!("../assets/songs/Neon City.ogg"),
    include_bytes!("../assets/songs/The Barrens.ogg"),
    include_bytes!("../assets/songs/Temporal Flow.ogg"),
    include_bytes!("../assets/songs/Dark Sky.ogg"),
];

/// In a browser, what the sound plays through: everything is mixed here, and a frame's worth of it is posted every frame (`pump`) to the
/// browser's own sound thread (web/sound.js), which plays it out. It is kept a sixteenth of a second ahead of what is heard, and never
/// gets further behind the game than that. Where a browser has no such thread (an old one, or a page not served over https), it is
/// handed over as small pieces to be played at set times instead: the same, but the browser has every piece to clear away after.
#[cfg(target_arch = "wasm32")]
struct OutputStream {
    ctx: web_sys::AudioContext,
    mixer: rodio::mixer::Mixer,
    mixed: rodio::mixer::MixerSource,
    rate: u32,
    /// The way to the sound thread: not there yet, there, or not to be had.
    way: std::rc::Rc<std::cell::RefCell<Way>>,
    /// The page's own clock when sound was last posted, and the part of a sample left over then.
    last: Option<f64>,
    owed: f64,
    /// (The other way.) When the next piece is to be heard.
    next: f64,
    piece: Vec<f32>,
    side: Vec<f32>,
}
#[cfg(target_arch = "wasm32")]
enum Way {
    Coming,
    Thread(web_sys::MessagePort),
    Pieces,
}
#[cfg(target_arch = "wasm32")]
impl OutputStream {
    /// How far ahead of what is heard sound is kept, in seconds: a frame that comes late by less than this is not heard.
    const AHEAD: f64 = 0.06;
    /// (The other way.) How many samples are handed over at a time.
    const PIECE: usize = 1024;

    fn open() -> Option<OutputStream> {
        use std::cell::RefCell;
        use std::rc::Rc;
        let ctx = web_sys::AudioContext::new().ok()?;
        let rate = ctx.sample_rate() as u32;
        let (mixer, mixed) = rodio::mixer::mixer(2, rate);
        let way = Rc::new(RefCell::new(Way::Coming));
        match ctx.audio_worklet().and_then(|w| w.add_module("sound.js")) {
            Ok(loading) => {
                let (ctx, way) = (ctx.clone(), way.clone());
                wasm_bindgen_futures::spawn_local(async move {
                    let made = async {
                        wasm_bindgen_futures::JsFuture::from(loading).await.ok()?;
                        let opts = web_sys::AudioWorkletNodeOptions::new();
                        opts.set_number_of_inputs(0);
                        opts.set_number_of_outputs(1);
                        opts.set_output_channel_count(&js_sys::Array::of1(&2.into()));
                        let node = web_sys::AudioWorkletNode::new_with_options(&ctx, "peek-sound", &opts).ok()?;
                        node.connect_with_audio_node(&ctx.destination()).ok()?;
                        node.port().ok()
                    }
                    .await;
                    *way.borrow_mut() = made.map_or(Way::Pieces, Way::Thread);
                });
            }
            Err(_) => *way.borrow_mut() = Way::Pieces,
        }
        Some(OutputStream { ctx, mixer, mixed, rate, way, last: None, owed: 0.0, next: 0.0, piece: Vec::new(), side: vec![0.0; Self::PIECE] })
    }
    fn mixer(&self) -> &rodio::mixer::Mixer {
        &self.mixer
    }
    fn pump(&mut self) {
        let now = self.ctx.current_time();
        let way = self.way.borrow();
        match &*way {
            Way::Coming => {}
            // as much as has been heard since the last time (the first time: as much as is kept ahead); after a long stop, not all of it
            Way::Thread(port) => {
                let due = match self.last {
                    Some(last) => (now - last).clamp(0.0, 0.25),
                    None => Self::AHEAD,
                } * self.rate as f64
                    + self.owed;
                self.last = Some(now);
                let n = due.floor();
                self.owed = due - n;
                if n < 1.0 {
                    return;
                }
                self.piece.clear();
                for _ in 0..n as usize * 2 {
                    self.piece.push(self.mixed.next().unwrap_or(0.0));
                }
                let arr = js_sys::Float32Array::from(&self.piece[..]);
                let _ = port.post_message_with_transferable(&arr, &js_sys::Array::of1(&arr.buffer()));
            }
            Way::Pieces => {
                // (nothing was ready in time, or it has been standing still: from now, not from then)
                if self.next < now + 0.01 {
                    self.next = now + 0.02;
                }
                let long = Self::PIECE as f64 / self.rate as f64;
                self.piece.resize(Self::PIECE * 2, 0.0);
                while self.next < now + Self::AHEAD + 0.02 {
                    for v in self.piece.iter_mut() {
                        *v = self.mixed.next().unwrap_or(0.0);
                    }
                    let Ok(buf) = self.ctx.create_buffer(2, Self::PIECE as u32, self.rate as f32) else { return };
                    for ch in 0..2 {
                        for (i, v) in self.side.iter_mut().enumerate() {
                            *v = self.piece[i * 2 + ch];
                        }
                        let _ = buf.copy_to_channel(&self.side, ch as i32);
                    }
                    let Ok(src) = self.ctx.create_buffer_source() else { return };
                    src.set_buffer(Some(&buf));
                    let _ = src.connect_with_audio_node(&self.ctx.destination());
                    let _ = src.start_with_when(self.next);
                    self.next += long;
                }
            }
        }
    }
    /// (?fps) Which way the sound goes.
    pub fn how(&self) -> &'static str {
        match &*self.way.borrow() {
            Way::Coming => "sound coming",
            Way::Thread(_) => "sound thread",
            Way::Pieces => "sound pieces",
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod fetched {
    use std::cell::RefCell;
    use std::sync::Arc;
    use wasm_bindgen::JsCast;

    thread_local! {
        static GOT: RefCell<[Option<Arc<[u8]>>; 8]> = const { RefCell::new([None, None, None, None, None, None, None, None]) };
        /// When each may be asked for (ms, as the clock has it): at once, to begin with, and never again once it is on its way.
        static ASK_AT: RefCell<[f64; 8]> = const { RefCell::new([0.0; 8]) };
    }

    async fn fetch(url: String) -> Option<Vec<u8>> {
        let win = web_sys::window()?;
        let resp: web_sys::Response = wasm_bindgen_futures::JsFuture::from(win.fetch_with_str(&url)).await.ok()?.dyn_into().ok()?;
        if !resp.ok() {
            return None;
        }
        let buf = wasm_bindgen_futures::JsFuture::from(resp.array_buffer().ok()?).await.ok()?;
        Some(js_sys::Uint8Array::new(&buf).to_vec())
    }

    /// A land's song, if it has come; if it has not been asked for, it is now. One that did not come is asked for again a while later.
    pub fn get(land: usize) -> Option<Arc<[u8]>> {
        if let Some(d) = GOT.with(|g| g.borrow()[land].clone()) {
            return Some(d);
        }
        if js_sys::Date::now() >= ASK_AT.with(|a| a.borrow()[land]) {
            ASK_AT.with(|a| a.borrow_mut()[land] = f64::INFINITY);
            let url = format!("songs/{}.ogg", super::NAMES[land].replace(' ', "%20"));
            wasm_bindgen_futures::spawn_local(async move {
                match fetch(url).await {
                    Some(d) => GOT.with(|g| g.borrow_mut()[land] = Some(Arc::from(d))),
                    None => ASK_AT.with(|a| a.borrow_mut()[land] = js_sys::Date::now() + 8000.0),
                }
            });
        }
        None
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Wave {
    Sine,
    Square,
    Triangle,
    Saw,
    Noise,
}

/// A tone: `wave` (a sine, if none is said), from `freq` Hz to `to` Hz over `ms`, after `delay` ms, falling in `release` ms.
#[derive(Clone, Copy)]
struct Tone {
    wave: Option<Wave>,
    freq: f32,
    to: f32,
    ms: f32,
    delay: f32,
    volume: f32,
    release: f32,
    duty: f32,
}
const T: Tone = Tone { wave: None, freq: 440.0, to: 0.0, ms: 120.0, delay: 0.0, volume: 1.0, release: -1.0, duty: 0.5 };

/// A tone, worked out sample by sample.
fn synth(t: &Tone, wave: Wave, volume: f32) -> Vec<f32> {
    let seconds = (t.ms / 1000.0).clamp(0.005, 10.0);
    let n = (seconds * RATE as f32) as usize;
    let attack = 0.003f32.clamp(0.0, seconds);
    let release = (if t.release < 0.0 { (seconds * 0.5).min(0.08) } else { t.release / 1000.0 }).clamp(0.0, seconds);
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    // noise: a new level at each turn of the pitch, so a low one rumbles and a high one hisses
    let (mut seed, mut level, mut turn) = (0x2545f491u32, 0.0f32, 1.0f32);
    for k in 0..n {
        let at = k as f32 / RATE as f32;
        let along = k as f32 / n.max(1) as f32;
        // the pitch slides evenly as the ear hears it: by ratio, not by hertz
        let hz = if t.freq > 0.0 && t.to > 0.0 { t.freq * (t.to / t.freq).powf(along) } else { t.freq.max(1.0) };
        phase = (phase + hz / RATE as f32).fract();
        let v = match wave {
            Wave::Sine => (phase * std::f32::consts::TAU).sin(),
            Wave::Square => if phase < t.duty.clamp(0.05, 0.95) { 0.7 } else { -0.7 },
            Wave::Saw => (phase * 2.0 - 1.0) * 0.8,
            Wave::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
            Wave::Noise => {
                turn += hz * 8.0 / RATE as f32;
                if turn >= 1.0 {
                    turn -= turn.floor();
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    level = (seed >> 8) as f32 / 8_388_608.0 - 1.0;
                }
                level
            }
        };
        let rise = if attack > 0.0 { (at / attack).min(1.0) } else { 1.0 };
        let fall = if release > 0.0 { ((seconds - at) / release).min(1.0) } else { 1.0 };
        out.push(v * rise * fall * 0.6 * volume);
    }
    out
}

const SCALE: [f32; 9] = [523.0, 587.0, 659.0, 784.0, 880.0, 1047.0, 1175.0, 1319.0, 1568.0];

/// A run of notes, one after another.
fn notes(hz: &[f32], ms: f32, gap: f32, volume: f32, release: f32, base: Tone) -> Vec<Tone> {
    hz.iter().enumerate().map(|(i, f)| Tone { freq: *f, ms, delay: i as f32 * gap, volume, release, ..base }).collect()
}

fn tones(s: Snd) -> Vec<Tone> {
    let noise = Some(Wave::Noise);
    match s {
        Snd::Jump => vec![Tone { freq: 330.0, to: 620.0, ms: 110.0, volume: 0.5, release: 60.0, ..T }],
        Snd::Land => vec![Tone { wave: Some(Wave::Triangle), freq: 140.0, to: 90.0, ms: 50.0, volume: 0.5, release: 40.0, ..T }],
        Snd::Fish(n) => vec![Tone { freq: SCALE[(n.max(1) as usize - 1).min(SCALE.len() - 1)], ms: 70.0, volume: 0.7, release: 70.0, duty: 0.3, ..T }],
        Snd::Gold => notes(&[784.0, 1047.0, 1319.0, 1568.0], 80.0, 60.0, 0.75, 80.0, T),
        Snd::Stomp => vec![Tone { wave: noise, freq: 600.0, to: 120.0, ms: 80.0, volume: 0.6, release: 60.0, ..T }, Tone { freq: 220.0, to: 520.0, ms: 110.0, volume: 0.6, release: 60.0, ..T }],
        Snd::Hurt => vec![Tone { wave: Some(Wave::Saw), freq: 300.0, to: 110.0, ms: 220.0, volume: 0.8, release: 120.0, ..T }],
        Snd::Over => [392.0, 330.0, 262.0, 196.0, 131.0].iter().enumerate().map(|(i, hz)| Tone { freq: *hz, to: hz * 0.94, ms: 190.0, delay: i as f32 * 170.0, volume: 0.8, release: 150.0, ..T }).collect(),
        Snd::Start => notes(&[392.0, 523.0, 784.0], 80.0, 75.0, 0.7, 70.0, T),
        Snd::Power => notes(&[392.0, 494.0, 587.0, 784.0, 988.0], 70.0, 55.0, 0.75, 60.0, T),
        Snd::Star => notes(&[659.0, 784.0, 1047.0, 784.0, 1047.0, 1319.0], 75.0, 70.0, 0.75, 60.0, Tone { duty: 0.3, ..T }),
        Snd::Shrink => notes(&[587.0, 440.0, 330.0], 80.0, 70.0, 0.7, 60.0, T),
        Snd::Heal => notes(&[523.0, 784.0], 120.0, 110.0, 0.6, 120.0, Tone { wave: Some(Wave::Sine), ..T }),
        Snd::Cut => vec![Tone { wave: noise, freq: 4200.0, to: 1400.0, ms: 70.0, volume: 0.4, release: 50.0, ..T }, Tone { freq: 520.0, to: 260.0, ms: 90.0, volume: 0.4, release: 60.0, ..T }],
        Snd::Pop => vec![Tone { freq: 1500.0, to: 500.0, ms: 55.0, volume: 0.55, release: 40.0, ..T }, Tone { wave: noise, freq: 3000.0, to: 1200.0, ms: 40.0, volume: 0.3, release: 30.0, ..T }],
        Snd::Boing => vec![Tone { freq: 180.0, to: 720.0, ms: 190.0, volume: 0.75, release: 90.0, ..T }],
        Snd::Bite => vec![Tone { wave: noise, freq: 1400.0, to: 200.0, ms: 70.0, volume: 0.7, release: 50.0, ..T }, Tone { wave: Some(Wave::Square), freq: 160.0, to: 70.0, ms: 120.0, volume: 0.7, release: 70.0, ..T }],
        Snd::Boom => vec![
            Tone { wave: noise, freq: 900.0, to: 60.0, ms: 320.0, volume: 1.0, release: 260.0, ..T },
            Tone { wave: Some(Wave::Saw), freq: 220.0, to: 40.0, ms: 260.0, volume: 0.9, release: 160.0, ..T },
            Tone { wave: Some(Wave::Square), freq: 660.0, to: 1320.0, ms: 90.0, delay: 40.0, volume: 0.5, release: 80.0, ..T },
        ],
        Snd::Shark => notes(&[196.0, 208.0, 196.0, 208.0, 262.0, 392.0], 90.0, 85.0, 0.7, 60.0, Tone { wave: Some(Wave::Saw), ..T }),
        Snd::Wind => vec![Tone { wave: noise, freq: 500.0, to: 1500.0, ms: 900.0, volume: 0.55, release: 400.0, ..T }, Tone { wave: noise, freq: 1500.0, to: 400.0, ms: 1700.0, delay: 800.0, volume: 0.5, release: 900.0, ..T }],
        Snd::Mark => notes(&[659.0, 880.0], 90.0, 90.0, 0.6, 80.0, T),
        // the dragon: a roar (a low saw falling, a rasp of noise over it), a bone spat, a slam of its claw, a hit in the mouth, its fall
        Snd::Roar => vec![
            Tone { wave: Some(Wave::Saw), freq: 150.0, to: 52.0, ms: 900.0, volume: 0.9, release: 400.0, ..T },
            Tone { wave: Some(Wave::Square), freq: 98.0, to: 46.0, ms: 800.0, delay: 60.0, volume: 0.45, release: 400.0, duty: 0.3, ..T },
            Tone { wave: noise, freq: 700.0, to: 160.0, ms: 900.0, volume: 0.6, release: 500.0, ..T },
        ],
        Snd::Spit => vec![Tone { wave: noise, freq: 900.0, to: 300.0, ms: 110.0, volume: 0.6, release: 60.0, ..T }, Tone { wave: Some(Wave::Square), freq: 260.0, to: 150.0, ms: 110.0, volume: 0.45, release: 60.0, ..T }],
        Snd::Squirt => vec![Tone { wave: noise, freq: 2600.0, to: 900.0, ms: 90.0, volume: 0.4, release: 50.0, ..T }, Tone { freq: 700.0, to: 1100.0, ms: 70.0, volume: 0.3, release: 40.0, ..T }],
        Snd::Thud => vec![Tone { wave: noise, freq: 700.0, to: 90.0, ms: 140.0, volume: 0.65, release: 90.0, ..T }, Tone { wave: Some(Wave::Triangle), freq: 120.0, to: 50.0, ms: 160.0, volume: 0.7, release: 90.0, ..T }],
        Snd::Swing => vec![Tone { wave: noise, freq: 2200.0, to: 600.0, ms: 120.0, volume: 0.45, release: 60.0, ..T }],
        Snd::Crack => vec![
            Tone { wave: noise, freq: 2600.0, to: 900.0, ms: 60.0, volume: 0.8, release: 50.0, ..T },
            Tone { wave: Some(Wave::Square), freq: 880.0, to: 1480.0, ms: 90.0, volume: 0.55, release: 70.0, duty: 0.25, ..T },
        ],
        Snd::DragonHurt => vec![
            Tone { wave: noise, freq: 1600.0, to: 200.0, ms: 220.0, volume: 0.9, release: 150.0, ..T },
            Tone { wave: Some(Wave::Saw), freq: 320.0, to: 90.0, ms: 380.0, delay: 30.0, volume: 0.8, release: 200.0, ..T },
        ],
        Snd::Slam => vec![
            Tone { wave: noise, freq: 500.0, to: 40.0, ms: 480.0, volume: 1.0, release: 380.0, ..T },
            Tone { wave: Some(Wave::Sine), freq: 95.0, to: 38.0, ms: 420.0, volume: 1.0, release: 300.0, ..T },
        ],
        Snd::Fire => vec![
            Tone { wave: noise, freq: 1400.0, to: 300.0, ms: 420.0, volume: 0.75, release: 250.0, ..T },
            Tone { wave: Some(Wave::Saw), freq: 110.0, to: 60.0, ms: 380.0, volume: 0.35, release: 200.0, ..T },
        ],
        Snd::Sizzle => vec![
            Tone { wave: noise, freq: 3200.0, to: 1500.0, ms: 650.0, volume: 0.45, release: 450.0, ..T },
            Tone { wave: Some(Wave::Sine), freq: 140.0, to: 70.0, ms: 220.0, volume: 0.6, release: 160.0, ..T },
        ],
        Snd::Crumble => {
            let mut v = vec![Tone { wave: noise, freq: 1200.0, to: 80.0, ms: 1800.0, volume: 0.9, release: 900.0, ..T }];
            v.extend([196.0, 165.0, 131.0, 98.0, 65.0].iter().enumerate().map(|(i, hz)| Tone { wave: Some(Wave::Saw), freq: *hz, to: hz * 0.8, ms: 260.0, delay: i as f32 * 220.0, volume: 0.6, release: 200.0, ..T }));
            v
        }
        Snd::Fanfare => notes(&[523.0, 659.0, 784.0, 1047.0, 784.0, 1047.0, 1319.0, 1568.0], 140.0, 130.0, 0.8, 160.0, Tone { duty: 0.3, ..T }),
        Snd::Grab => notes(&[440.0, 554.0, 659.0, 880.0], 70.0, 60.0, 0.7, 60.0, T),
    }
}

pub struct Audio {
    out: Option<OutputStream>,
    sink: Option<Sink>,
    pub muted: bool,
    volume: f32,
    cur: Option<usize>,  // the song last started (it may have ended)
    next: Option<usize>, // the song to start once the one playing has faded
    #[allow(dead_code)]
    wait: Option<usize>, // (in a browser) the song to start once it has been fetched
    want: bool,          // sound is wanted, but what plays it is not open yet (a browser opens it at the first key or touch)
    fade: f32,           // how loud the music is meanwhile, 0 to 1
    /// The name of a song that has just started, for the scene to show.
    pub started: Option<&'static str>,
}

impl Audio {
    /// With `on` false (a test), or with nothing to play through, everything here does nothing.
    pub fn new(on: bool) -> Audio {
        let mut a = Audio { out: None, sink: None, muted: false, volume: 0.55, cur: None, next: None, wait: None, want: on, fade: 1.0, started: None };
        if cfg!(not(target_arch = "wasm32")) {
            a.wake();
        }
        a
    }

    /// Opens what the sound plays through, if it is wanted and not open. A browser lets a page be heard only once it has been pressed or
    /// touched: there, this is for then. True if it opened now.
    pub fn wake(&mut self) -> bool {
        if !self.want || self.out.is_some() {
            return false;
        }
        self.want = false;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.out = OutputStreamBuilder::open_default_stream().ok().map(|mut o| {
                o.log_on_drop(false);
                o
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.out = OutputStream::open();
        }
        self.out.is_some()
    }

    pub fn play(&mut self, s: Snd) {
        let Some(out) = &self.out else { return };
        if self.muted {
            return;
        }
        for t in tones(s) {
            let wave = t.wave.unwrap_or(Wave::Sine);
            let buf = rodio::buffer::SamplesBuffer::new(1, RATE, synth(&t, wave, t.volume * 0.22));
            if t.delay > 0.0 {
                out.mixer().add(buf.delay(Duration::from_secs_f32(t.delay / 1000.0)));
            } else {
                out.mixer().add(buf);
            }
        }
    }

    fn playing(&self) -> bool {
        self.sink.as_ref().is_some_and(|s| !s.empty())
    }

    fn start(&mut self, land: usize) {
        if let Some(s) = self.sink.take() {
            s.stop();
        }
        self.cur = Some(land);
        let Some(out) = &self.out else { return };
        if self.muted {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let data = SONGS[land];
        #[cfg(target_arch = "wasm32")]
        let Some(data) = fetched::get(land) else {
            self.wait = Some(land);
            return;
        };
        self.wait = None;
        let Ok(song) = rodio::Decoder::new_vorbis(Cursor::new(data)) else { return };
        let sink = Sink::connect_new(out.mixer());
        sink.set_volume(self.volume * self.fade * self.fade);
        sink.append(song);
        self.sink = Some(sink);
        self.started = Some(NAMES[land]);
    }

    /// What should be playing now is, if it is not already. `again`: start it even if it is the song that was last started and has ended.
    pub fn sync(&mut self, land: usize, again: bool) {
        if self.muted || self.out.is_none() {
            return;
        }
        let land = if land < NAMES.len() { land } else { DRAGON_SONG };
        if Some(land) == self.cur && (self.playing() || !again) {
            self.next = None;
            return;
        }
        // over what is playing, after a fade; into silence, at once
        if self.playing() {
            self.next = Some(land);
        } else {
            self.next = None;
            self.fade = 1.0;
            self.start(land);
        }
    }

    /// M: everything silent, or heard again.
    pub fn hush(&mut self, on: bool, land: usize) {
        self.muted = on;
        if on {
            if let Some(s) = self.sink.take() {
                s.stop();
            }
            self.cur = None;
            self.next = None;
            self.wait = None;
        } else {
            self.sync(land, true);
        }
    }

    /// (?fps) How the sound is played, in a browser.
    pub fn how(&self) -> &'static str {
        #[cfg(target_arch = "wasm32")]
        if let Some(out) = &self.out {
            return out.how();
        }
        ""
    }

    pub fn tick(&mut self, dt: f32) {
        #[cfg(target_arch = "wasm32")]
        if let Some(out) = self.out.as_mut() {
            out.pump();
        }
        // (in a browser) the song that was waited for has come: it starts, if it is still the one wanted
        #[cfg(target_arch = "wasm32")]
        if let Some(l) = self.wait {
            if self.cur != Some(l) || self.muted {
                self.wait = None;
            } else if fetched::get(l).is_some() {
                self.start(l);
            }
        }
        // the fade: down while a song waits its turn, then it starts, and up again
        let was = self.fade;
        if let Some(n) = self.next {
            self.fade = (self.fade - dt / 1.5).max(0.0);
            if self.fade == 0.0 {
                self.next = None;
                self.start(n);
            }
        } else if self.fade < 1.0 {
            self.fade = (self.fade + dt / 1.5).min(1.0);
        }
        if self.fade != was {
            if let Some(s) = &self.sink {
                s.set_volume(self.volume * self.fade * self.fade);
            }
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn every_song_plays() {
        for (i, data) in SONGS.iter().enumerate() {
            let song = rodio::Decoder::new_vorbis(Cursor::new(*data)).unwrap_or_else(|e| panic!("{}: {e}", NAMES[i]));
            assert!(song.total_duration().map_or(true, |d| d.as_secs() > 30), "{} is too short", NAMES[i]);
        }
        assert_eq!(NAMES[DRAGON_SONG], "Temporal Flow");
    }
}
