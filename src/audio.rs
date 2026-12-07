//! What is heard: tones made on the spot, and her music: a song for each land, which comes inside the program.
//!
//! What plays: the meadow's song as soon as the game is opened, and then coming into a land starts its song, once: if it ends before the land
//! does, there is silence until the next land. A pause, the end of a run and a new run in the same land leave what is playing alone (a new run
//! starts the land's song again only if it had ended). M silences it with the rest. One song gives way to another by a fade: the one playing
//! goes quiet over a second and a half, then the new one starts and comes in over as long.

use crate::game::Snd;
use rodio::{OutputStream, OutputStreamBuilder, Sink, Source};
use std::io::Cursor;
use std::time::Duration;

const RATE: u32 = 44100;
static SONGS: [(&str, &[u8]); 6] = [
    ("Meadow", include_bytes!("../assets/songs/Meadow.ogg")),
    ("Ice", include_bytes!("../assets/songs/Ice.ogg")),
    ("Desert", include_bytes!("../assets/songs/Desert.ogg")),
    ("Lava Cave", include_bytes!("../assets/songs/Lava Cave.ogg")),
    ("Neon City", include_bytes!("../assets/songs/Neon City.ogg")),
    ("The Barrens", include_bytes!("../assets/songs/The Barrens.ogg")),
];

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
    }
}

pub struct Audio {
    out: Option<OutputStream>,
    sink: Option<Sink>,
    pub muted: bool,
    volume: f32,
    cur: Option<usize>,  // the song last started (it may have ended)
    next: Option<usize>, // the song to start once the one playing has faded
    fade: f32,           // how loud the music is meanwhile, 0 to 1
    /// The name of a song that has just started, for the scene to show.
    pub started: Option<&'static str>,
}

impl Audio {
    /// With `on` false (a test), or with nothing to play through, everything here does nothing.
    pub fn new(on: bool) -> Audio {
        let out = if on { OutputStreamBuilder::open_default_stream().ok() } else { None };
        let out = out.map(|mut o| {
            o.log_on_drop(false);
            o
        });
        Audio { out, sink: None, muted: false, volume: 0.55, cur: None, next: None, fade: 1.0, started: None }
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
        let Ok(song) = rodio::Decoder::new_vorbis(Cursor::new(SONGS[land].1)) else { return };
        let sink = Sink::connect_new(out.mixer());
        sink.set_volume(self.volume * self.fade * self.fade);
        sink.append(song);
        self.sink = Some(sink);
        self.started = Some(SONGS[land].0);
    }

    /// What should be playing now is, if it is not already. `again`: start it even if it is the song that was last started and has ended.
    pub fn sync(&mut self, land: usize, again: bool) {
        if self.muted || self.out.is_none() {
            return;
        }
        let land = land.min(5);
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
        } else {
            self.sync(land, true);
        }
    }

    pub fn tick(&mut self, dt: f32) {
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
