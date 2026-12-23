//! What is seen: the window, the view, what is over it, the card. It draws what the game says (game.rs) and knows none of its rules. The world is
//! measured in tiles (the view is 18 wide and 10 high, `cs` pixels each), x to the right and y up from the foot of the view; `cam` is the tile at
//! its left edge.

use crate::canvas::*;
use crate::fx::{Emitter, Particles, Shape, Spring};
use crate::game::{clock_text, Ev, Game, OVER, PLAY, TITLE, VICTORY, WON};

/// The window's own colours.
#[derive(Clone, Copy)]
pub struct Theme {
    pub ink: Col,
    pub faint: Col,
    pub mint: Col,
    pub minthi: Col,
    pub tint: Col,
    pub deep: Col,
    pub alert: Col,
}
impl Default for Theme {
    fn default() -> Self {
        Theme { ink: hex(0xe0e6f2), faint: hex(0xd9e0ea), mint: hex(0xfed6e1), minthi: hex(0xfff0f4), tint: hex(0x253f5f), deep: hex(0x142334), alert: hex(0xebaaba) }
    }
}
pub fn sd(deg: f32) -> f32 {
    deg.to_radians().sin()
}
pub fn cd(deg: f32) -> f32 {
    deg.to_radians().cos()
}
pub fn fract(x: f32) -> f32 {
    x - x.floor()
}
pub fn md(a: f32, b: f32) -> f32 {
    a.rem_euclid(b)
}
/// A number from 0 to 1 for a whole number, always the same.
pub fn rnd(n: f32) -> f32 {
    let mut x = n as i32 as u32;
    x = (x ^ 61) ^ (x >> 16);
    x = x.wrapping_add(x << 3);
    x ^= x >> 4;
    x = x.wrapping_mul(0x27d4eb2d);
    x ^= x >> 15;
    (x >> 8) as f32 / (1u32 << 24) as f32
}
/// One of several, by number.
pub fn pk<T: Copy, const N: usize>(i: usize, v: [T; N]) -> T {
    v[i.min(N - 1)]
}
fn b01(b: bool) -> f32 {
    if b { 1.0 } else { 0.0 }
}

/// The view as pixel graphics: how many pixels a tile is (three of them are 112: Peek, a tile and a half tall, is 56), and the whole view.
pub const TILE_PX: f32 = 112.0 / 3.0;
pub const VIEW_PX: (u32, u32) = (672, 374);
/// How big each picture of who runs is on the title card (the sheet's pixels: make_sprites.py's CHIP).
const CHIP: f32 = 48.0;

/// Where things are in the window, and the colours of the world: everything the drawing needs to know.
#[derive(Clone, Copy)]
pub struct K {
    #[allow(dead_code)]
    pub w: f32,
    #[allow(dead_code)]
    pub h: f32,
    pub top: f32,
    pub bot: f32,
    pub cs: f32,
    pub u: f32,
    pub fx0: f32,
    pub fy0: f32,
    pub fw: f32,
    pub fh: f32,
    pub wc: f32,
    pub pr: f32,
    pub jy: f32,
    pub time: f32,
    pub cam: f32,
    /// How far what stands far off has sunk (the view's pixels), while they are up in the air.
    pub sink: f32,
    pub nt: f32,
    pub bi: [f32; 6],
    pub th: Theme,
    pub sky_a: Col,
    pub sky_b: Col,
    pub grass: Col,
    pub sand: Col,
    pub dust: Col,
    pub neon_a: Col,
    pub neon_b: Col,
    pub fishc: Col,
    pub goldc: Col,
    pub watc: Col,
    pub lavc: Col,
    pub lavh: Col,
    pub nipc: Col,
    pub rain: Col,
    pub bunc: Col,
    pub wtx: Col,
}

/// What can be pressed.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Zone {
    Close,
    Move,
    Go,
    Easy,
    /// Who runs (0 Peek, 1 Akane): her picture on the title, once there is a choice.
    Who(u8),
    View,
}

/// What a finger presses, where there are no keys.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pad {
    Left,
    Right,
    Jump,
    /// (In the air: up, and down, in place of left and right.)
    Up,
    Down,
    Bite,
    Pause,
    Sound,
}

pub struct Scene {
    pub time: f32,
    pub theme: Theme,
    // ── motion ──
    shk: Spring,   // the view jolts when Peek is hurt
    pub lsq: Spring, // Peek squashes as she lands, and stretches as she leaves the ground
    pub joy: Spring, // a fish just eaten: happy eyes for a moment
    fpop: Spring,  // the fish count jumps
    hpop: Spring,  // the hearts shake
    dim: Spring,   // the view dims under the title, a pause and the end
    ovk: Spring,   // the card over the view
    cover: Spring, // the title's painting
    pub whom: Spring, // and whose it is: 0 Peek's, 1 Akane's
    nt: Spring,
    bi: [Spring; 6], // how much the far-off is each land
    pub bg: Spring,  // she grows, and shrinks back
    pub sk: Spring,  // the star's glow
    hlp: Spring,   // a heart come back hops
    pub bng: Spring, // a cushion springs back
    pub chp: Spring, // a bite: she swells for a moment
    pub sb: Spring,  // a critter gone: its stars fly out (0 to 1)
    pub bm: Spring,  // a critter bitten: it bursts (0 to 1)
    easyk: Spring,
    xh: Spring,
    pill: Spring,
    // when each last happened (below 0: never): what a burst of particles starts from
    pub t_got: f32,
    pub t_gold: f32,
    pub t_power: f32,
    pub t_boom: f32,
    /// (she landed hard; she was hurt)
    pub t_land: f32,
    pub t_flew: f32,
    pub t_hurt: f32,
    /// (the dragon: a bone hit back or broken, the dragon hit, its slam, its fall, its rising, and beating it)
    pub t_crack: f32,
    pub t_dhit: f32,
    pub t_slam: f32,
    pub t_crumble: f32,
    pub t_rise: f32,
    pub t_win: f32,
    pub em: Vec<Emitter>,
    // the pointer
    pub hot: Option<Zone>,
    pub pressed: Option<Zone>,
    /// The song that has just started, and the seconds since it did.
    pub song: String,
    pub song_t: f32,
    /// In a browser: the page is the window, so there is no bar to move it by, no cross and no edge of its own.
    pub bare: bool,
    /// A finger has touched it: what is pressed is drawn (see `pads`), and what is said of keys is said of that.
    pub touch: bool,
    /// Which of them are held now: left, right, jump, bite.
    pub held: [bool; 4],
    /// A test's (?fps): how fast it is drawn, written in the corner.
    pub fps: Option<String>,
}

impl Scene {
    pub fn new() -> Scene {
        Scene {
            time: 0.0, theme: Theme::default(),
            shk: Spring::new(0.0, 420.0, 13.0), lsq: Spring::new(0.0, 300.0, 16.0), joy: Spring::over(0.0, 0.9), fpop: Spring::new(0.0, 160.0, 14.0),
            hpop: Spring::new(0.0, 160.0, 12.0), dim: Spring::calm(1.0), ovk: Spring::lively(1.0), cover: Spring::over(1.0, 0.5), whom: Spring::over(0.0, 0.35), nt: Spring::over(0.0, 2.0), bi: [Spring::over(0.0, 2.0); 6],
            bg: Spring::new(0.0, 140.0, 11.0), sk: Spring::quick(0.0), hlp: Spring::new(0.0, 200.0, 10.0), bng: Spring::new(0.0, 260.0, 9.0),
            chp: Spring::over(0.0, 0.26), sb: Spring::over(1.0, 0.52), bm: Spring::over(1.0, 0.7), easyk: Spring::lively(0.0), xh: Spring::quick(0.0),
            pill: Spring::calm(0.0), t_got: -1.0, t_gold: -1.0, t_power: -1.0, t_boom: -1.0, t_land: -1.0, t_flew: -1.0, t_hurt: -1.0, t_crack: -1.0, t_dhit: -1.0, t_slam: -1.0, t_crumble: -1.0, t_rise: -1.0, t_win: -1.0,
            em: (0..28).map(|i| Emitter::new(i * 7 + 3)).collect(),
            hot: None, pressed: None, song: String::new(), song_t: 9.0, bare: false, touch: false, held: [false; 4], fps: None,
        }
    }

    /// What the game said happened, as motion.
    pub fn on(&mut self, e: Ev) {
        match e {
            Ev::Got => {
                self.joy.jump(1.0, 0.0);
                self.fpop.impulse(7.0);
                self.t_got = self.time;
            }
            Ev::Gold => {
                self.fpop.impulse(12.0);
                self.t_gold = self.time;
            }
            Ev::Hurt => {
                self.t_hurt = self.time;
                self.shk.impulse(300.0);
                self.hpop.impulse(9.0);
            }
            Ev::Land => {
                self.t_land = self.time;
                self.lsq.impulse(5.0);
            }
            Ev::Jumped => self.lsq.impulse(-4.0),
            Ev::Flew => {
                self.lsq.impulse(-5.0);
                self.t_flew = self.time;
            }
            Ev::Stomp => {
                self.lsq.impulse(-3.0);
                self.sb.jump(0.0, 1.0);
            }
            Ev::Chomp => self.chp.jump(1.0, 0.0),
            Ev::Cut => {
                self.bm.jump(0.0, 1.0);
                self.shk.impulse(110.0);
                self.lsq.impulse(-3.0);
            }
            Ev::BigCut => {
                self.bm.jump(0.0, 1.0);
                self.shk.impulse(220.0);
                self.lsq.impulse(-4.0);
            }
            Ev::Boom => {
                self.bm.jump(0.0, 1.0);
                self.shk.impulse(260.0);
                self.lsq.impulse(-5.0);
                self.t_boom = self.time;
            }
            Ev::Power => {
                self.lsq.impulse(-6.0);
                self.fpop.impulse(6.0);
                self.t_power = self.time;
            }
            Ev::Healed => self.hlp.impulse(160.0),
            Ev::Rise => {
                self.t_rise = self.time;
                self.shk.impulse(200.0);
            }
            Ev::Rumble => self.shk.impulse(240.0),
            Ev::DragonHit => {
                self.t_dhit = self.time;
                self.shk.impulse(320.0);
            }
            Ev::Slam => {
                self.t_slam = self.time;
                self.shk.impulse(420.0);
            }
            Ev::Crumble => {
                self.t_crumble = self.time;
                self.shk.impulse(500.0);
            }
            Ev::Crack => self.t_crack = self.time,
            Ev::Grab => {
                self.joy.jump(1.0, 0.0);
                self.t_power = self.time;
            }
            Ev::Victory => self.t_win = self.time,
            Ev::Boing => {
                self.bng.impulse(9.0);
                self.lsq.impulse(-7.0);
            }
            _ => {}
        }
    }

    pub fn update(&mut self, dt: f32, g: &Game) {
        self.time += dt;
        if self.song_t < 5.0 {
            self.song_t += dt;
        }
        let playing = g.state == PLAY;
        self.dim.target = b01(!playing);
        self.ovk.target = b01(!playing);
        self.cover.target = b01(g.state == TITLE);
        self.whom.target = b01(g.who == 1);
        self.nt.target = g.nite;
        for i in 1..6 {
            self.bi[i].target = b01(g.bio as usize == i);
        }
        self.bg.target = b01(g.p.big > 0.0);
        self.sk.target = b01(g.p.star > 0.0);
        self.easyk.target = b01(g.easy);
        self.xh.target = b01(self.hot == Some(Zone::Close));
        self.pill.target = b01(self.hot == Some(Zone::Go));
        for s in [&mut self.shk, &mut self.lsq, &mut self.joy, &mut self.fpop, &mut self.hpop, &mut self.dim, &mut self.ovk, &mut self.cover, &mut self.whom, &mut self.nt, &mut self.bg, &mut self.sk, &mut self.hlp, &mut self.bng, &mut self.chp, &mut self.sb, &mut self.bm, &mut self.easyk, &mut self.xh, &mut self.pill] {
            s.step(dt);
        }
        for s in self.bi.iter_mut() {
            s.step(dt);
        }
    }

    /// Something is still moving: the next frame is wanted soon.
    pub fn lively(&self, g: &Game) -> bool {
        g.state == PLAY || g.state == TITLE || g.state == VICTORY || g.state == WON || (self.ovk.x - self.ovk.target).abs() > 0.002 || (self.cover.x - self.cover.target).abs() > 0.002 || self.shk.x.abs() > 0.05
    }

    // ── the shape of the window, and the colours of the world ──
    pub fn k(&self, w: f32, h: f32, g: &Game) -> K {
        let th = self.theme;
        // (a page: the view is as big as fits; under it, the keys, unless fingers play)
        let (top, bot, spare) = if !self.bare { (54.0, 30.0, (28.0, 12.0)) } else if self.touch { (0.0, 0.0, (0.0, 0.0)) } else { (0.0, 30.0, (16.0, 12.0)) };
        let cs = ((w - spare.0) / 18.0).min((h - top - bot - spare.1) / 10.0).floor().max(10.0); // a tile
        let u = cs / 48.0;
        let fx0 = (w / 2.0 - 9.0 * cs).round(); // the view
        // (held upright, a phone has the view at its top and the thumbs under it)
        let fy0 = if self.touch && h > w { 0.0 } else { (top + (h - top - bot - 10.0 * cs) / 2.0).round() };
        let nt = self.nt.x;
        let bi = [0.0, self.bi[1].x, self.bi[2].x, self.bi[3].x, self.bi[4].x, self.bi[5].x];
        let time = self.time;
        let sky_a0 = mix(hex(0x2c4f8a), hex(0x0a1024), nt);
        let sky_b0 = mix(hex(0x7fb4e6), hex(0x1f3358), nt);
        // the cave: dark, and red from below; the city: night, violet below; the wasteland: dust
        let sky_a = mix(mix(mix(sky_a0, hex(0x100810), 0.94 * bi[3]), hex(0x0a0524), 0.95 * bi[4]), hex(0x55493c), 0.9 * bi[5]);
        let sky_b = mix(mix(mix(mix(mix(sky_b0, hex(0xeef7ff), 0.45 * bi[1]), hex(0xffdca0), 0.45 * bi[2]), hex(0x54181a), 0.92 * bi[3]), hex(0x6a1a7c), 0.92 * bi[4]), hex(0xcdb083), 0.9 * bi[5]);
        // (Akane's blood moon: the sky goes red as it comes on)
        let blood = g.moon();
        let (sky_a, sky_b) = (mix(sky_a, hex(0x2a0508), 0.55 * blood), mix(sky_b, hex(0x8a1626), 0.5 * blood));
        let grass = hex(0x63e6a0);
        let lavc = hex(0xff6a2a);
        let bunc = hex(0x9aa3b5); // the dust bunny
        K {
            w, h, top, bot, cs, u, fx0, fy0, fw: 18.0 * cs, fh: 10.0 * cs,
            wc: 22.0 * 1.0,
            pr: 16.0 * u,
            jy: self.shk.x * 0.05,
            time, cam: (g.cam * TILE_PX).round() / TILE_PX, sink: 0.0, nt, bi, th, sky_a, sky_b, grass,
            sand: mix(grass, hex(0xf6dc9a), 0.88),
            dust: mix(grass, hex(0xcbbd9f), 0.9),
            
            neon_a: hex(0x35e8ff),
            neon_b: hex(0xff2bd6),
            
            
            fishc: hex(0xffb86b),
            goldc: hex(0xffd84a),
            watc: hex(0x5cc8ff),
            lavc,
            lavh: mix(lavc, hex(0xfff2a0), 0.75),
            nipc: hex(0x63e6a0),
            // the star's colours, going round
            rain: rgb(0.6 + 0.4 * sd(time * 500.0), 0.6 + 0.4 * sd(time * 500.0 + 120.0), 0.6 + 0.4 * sd(time * 500.0 + 240.0)),
            bunc,
            wtx: WHITE, // words on the card
        }
    }

    /// How big one pixel of the button is where a finger presses it: 1.3 of the page's, or the next whole number of the view's pixels.
    /// (But never wider than the card it is on has room for.)
    fn go_dot(dot: f32, cs: f32) -> f32 {
        let most = (cs * 7.0 / 104.0 / dot).floor().max(1.0);
        dot * (1.3 / dot).ceil().clamp(1.0, most)
    }

    /// The middle of the card across: the title's is on the right, clear of who is in the painting.
    fn card_x(k: &K, state: u8) -> f32 {
        k.fx0 + if state == TITLE { 13.7 * k.cs } else { k.fw / 2.0 }
    }
    /// How far down from the card's middle its button is, and the switch of easy mode (in tiles).
    fn go_y(state: u8, touch: bool) -> f32 {
        if state == TITLE { 0.78 } else if touch { 0.12 } else { -0.05 }
    }
    const EASY_Y: f32 = 4.05;

    /// Where on the title each of the two who can run is: side by side under the game's name.
    fn who_at(ccx: f32, ccy: f32, cs: f32, who: u8) -> (f32, f32) {
        (ccx + if who == 0 { -1.1 } else { 1.1 } * cs, ccy - 1.1 * cs)
    }

    /// What is under the pointer.
    pub fn zone_at(&self, x: f32, y: f32, w: f32, h: f32, g: &Game) -> Option<Zone> {
        let k = self.k(w, h, g);
        let (cs, u) = (k.cs, k.u);
        let (ccx, ccy) = (Self::card_x(&k, g.state), k.fy0 + 4.6 * cs);
        let inside = |cx: f32, cy: f32, bw: f32, bh: f32| (x - cx).abs() <= bw / 2.0 && (y - cy).abs() <= bh / 2.0;
        if !self.bare && inside(w - 30.0, k.top / 2.0 + 1.0, 34.0, 34.0) {
            return Some(Zone::Close);
        }
        let gd = Self::go_dot(cs / TILE_PX, cs);
        if g.state != PLAY && self.touch && inside(ccx, ccy + Self::go_y(g.state, true) * cs, 104.0 * gd + 24.0, 26.0 * gd + 14.0) {
            return Some(Zone::Go);
        }
        if g.state != PLAY && inside(ccx, ccy + Self::go_y(g.state, false) * cs, 136.0 * u, 32.0 * u) {
            return Some(Zone::Go);
        }
        if g.state == TITLE && inside(ccx - 105.0 * u, ccy + Self::EASY_Y * cs, 44.0 * u, 28.0 * u) {
            return Some(Zone::Easy);
        }
        if g.state == TITLE && g.unlocked {
            for w in 0..2u8 {
                let (wx, wy) = Self::who_at(ccx, ccy, cs, w);
                if inside(wx, wy, CHIP * cs / TILE_PX + 6.0, CHIP * cs / TILE_PX + 6.0) {
                    return Some(Zone::Who(w));
                }
            }
        }
        if g.state == PLAY && (g.p.shark > 0.0 || g.armed()) && x >= k.fx0 && x < k.fx0 + k.fw && y >= k.fy0 && y < k.fy0 + k.fh {
            return Some(Zone::View);
        }
        if !self.bare && y < k.top {
            return Some(Zone::Move);
        }
        None
    }

    /// Where what a finger presses is drawn: the middle of left, right, jump, bite, the pause and the sound, and how big one pixel of them
    /// is. Left and right are side by side under the left thumb, 60 pixels across each, as jump and bite are; the two small ones are 28.
    pub fn pads(&self, w: f32, h: f32, k: &K) -> ([(f32, f32); 6], f32) {
        // (as big as the view's pixels, or where those are small, a phone held upright, a whole number of times as big: a thumb is as wide as it is)
        let dot = k.cs / TILE_PX;
        // (the same size under a thumb on every page, however big the view on it came out: not a whole number of the view's pixels)
        let d = 1.05 + 0.0 * dot;
        let m = 10.0 * d;
        let y = h - m - 30.0 * d;
        let (lx, jx) = (m + 30.0 * d, w - m - 30.0 * d);
        // the small ones: beside the view where there is room, or else under it, or else in its corner, under the fish
        let sy = if k.fx0 >= 36.0 * d { m + 14.0 * d } else if h - (k.fy0 + k.fh) >= 120.0 * d { k.fy0 + k.fh + m + 14.0 * d } else { k.fy0 + 1.45 * k.cs };
        let sx = w - m - 14.0 * d;
        ([(lx, y), (lx + 70.0 * d, y), (jx, y), (jx - 68.0 * d, y - 14.0 * d), (sx, sy), (sx - 34.0 * d, sy)], d)
    }

    /// What a finger at (x, y) presses. Left and right are the whole left of the page between them (whichever side of the gap between
    /// the two it is on), and jump the whole right of it: a thumb need not look, and sliding from one arrow to the other turns her round.
    pub fn pad_at(&self, x: f32, y: f32, w: f32, h: f32, g: &Game) -> Option<Pad> {
        let k = self.k(w, h, g);
        let (at, d) = self.pads(w, h, &k);
        let near = |i: usize, r: f32| (x - at[i].0).hypot(y - at[i].1) <= r * d;
        if near(5, 19.0) {
            return Some(Pad::Sound);
        }
        if g.state != PLAY {
            return None;
        }
        if near(4, 19.0) {
            return Some(Pad::Pause);
        }
        if (g.p.shark > 0.0 || g.armed()) && near(3, 36.0) {
            return Some(Pad::Bite);
        }
        if g.airborne() {
            //  (in the air the left thumb goes up and down, and the whole right of the page slashes)
            let mid = (at[0].0 + at[1].0) / 2.0;
            return if x < w * 0.4 { Some(if x < mid { Pad::Up } else { Pad::Down }) } else if x > w * 0.6 { Some(Pad::Bite) } else { None };
        }
        if x < w * 0.4 {
            return Some(if x < (at[0].0 + at[1].0) / 2.0 { Pad::Left } else { Pad::Right });
        }
        if x > w * 0.6 {
            return Some(Pad::Jump);
        }
        None
    }

    pub fn draw(&mut self, c: &mut Canvas, w: f32, h: f32, g: &Game) {
        let k = self.k(w, h, g);
        let K { th, cs, u, fx0, fy0, fw, fh, wc, pr, jy, top, bot, .. } = k;
        let (ink, deep, mint, tint, faint) = (th.ink, th.deep, th.mint, th.tint, th.faint);
        let time = self.time;

        // ── the window ──
        let col = mix(mix(tint, BLACK, 0.7), ink, 0.3);
        let (bare, touch) = (self.bare, self.touch);
        c.rect(0.0, 0.0, w, h, if bare { 0.0 } else { wc }, col);

        // ── the top: its name, and the cross ──
        if !bare {
            c.text("PEEK RUN", 22.0, top / 2.0 + 2.0, t(15.0, 800, 0.0, ink.o(0.85)));
            if g.muted {
                c.text("sound off", w - 58.0, top / 2.0 + 2.0, t(11.0, 600, 1.0, faint));
            }
            //  the clock: how long she has been playing (it stops while paused, and for good once the run is won)
            if state_shows_clock(g.state) {
                c.text(&clock_text(g.clock), w / 2.0, top / 2.0 + 2.0, t(16.0, 800, 0.5, if g.state == WON { th.minthi } else { ink.o(0.9) }));
            }
            let xh = self.xh.x.clamp(0.0, 1.0);
            let (xx, xy) = (w - 30.0, top / 2.0 + 1.0);
            c.rectc(xx, xy, 30.0, 30.0, 15.0, th.alert.o(0.85 * xh));
            c.line(xx - 5.0, xy - 5.0, xx + 5.0, xy + 5.0, 2.0, mix(ink, WHITE, xh));
            c.line(xx + 5.0, xy - 5.0, xx - 5.0, xy + 5.0, 2.0, mix(ink, WHITE, xh));
        }

        // ── the view ──
        c.rect(fx0 - 7.0, fy0 - 7.0 + jy, fw + 14.0, fh + 14.0, pr + 5.0, deep.o(0.3));
        //  All that is in it is pixel graphics: drawn small (a tile 37 pixels and a third, so that Peek's pixels are its own) and shown big.
        //  (but on the title: there a painting fills the view, smooth, and only the words over it are pixels)
        let title = g.state == TITLE;
        if title {
            c.clip_rect(fx0, fy0 + jy, fw, fh, pr);
            self.painting(c, &k, 1.0);
            c.unclip();
        }
        c.layer_begin(fx0, fy0 + jy, fw, fh * VIEW_PX.1 as f32 / (10.0 * TILE_PX), VIEW_PX.0, VIEW_PX.1);
        if !title {
            self.in_play(c, g, &k);
        }

        let dot = cs / TILE_PX; // one pixel of the view
        let pic = |c: &mut Canvas, x: f32, y: f32, at: [f32; 4]| crate::world::sprite(c, &k, x, y + jy, at, false);

        // ── the card over the view: the title, a pause, the end ──
        let ovk = self.ovk.x;
        let (ccx, ccy) = (Self::card_x(&k, g.state), fy0 + 4.6 * cs);
        let (cw, ch) = (8.6 * cs, 6.6 * cs);
        let state = g.state;
        if ovk > 0.02 {
            c.push_alpha(ovk.clamp(0.0, 1.0));
            c.push_move(0.0, (18.0 * (1.0 - ovk) / dot).round() * dot);
            let (bx, by) = (ccx - cw / 2.0, ccy - ch / 2.0);
            let won = state == VICTORY || state == WON;
            if state == TITLE {
                //  (no card: the painting is under it)
            } else if !won {
                c.rect(bx, by, cw, ch, pr, mix(tint, BLACK, 0.6).o(0.84));
                c.rect_stroke(bx, by, cw, ch, pr, 1.2, ink.o(0.16));
            } else {
                self.victory(c, g, &k);
            }

            let dark_out = mix(deep, BLACK, 0.6);
            if state == TITLE {
                let wave = |n: usize| 5.0 * u * sd(time * 150.0 - n as f32 * 42.0);
                let (ty, ts) = (ccy - 3.3 * cs, 62.0 * u);
                let sh = 14.0 * u;
                let shc = BLACK;
                for (grow, o) in [(sh * 0.9, 0.1), (sh * 0.55, 0.14), (sh * 0.25, 0.2)] {
                    c.text("PEEK RUN", ccx, ty + 4.0 * u, TextOpts { outline: Some((grow, shc.o(o))), letter_dy: Some(&wave), ..t(ts, 800, 0.5, shc.o(0.0)) });
                }
                c.text("PEEK RUN", ccx, ty, TextOpts { size: ts, weight: 800, ax: 0.5, paint: Paint::Linear([ccx - 3.0 * cs, 0.0], [ccx + 3.0 * cs, 0.0], &[(0.0, k.fishc), (0.5, k.goldc), (1.0, k.grass)]), outline: Some((2.5 * u, dark_out)), letter_dy: Some(&wave) });
                if g.unlocked {
                    //  the dragon has been beaten: who runs is to choose, Peek or Akane, each a picture beside the name (the one chosen lit)
                    c.text(if touch { "choose who runs" } else { "← → choose who runs" }, ccx, ccy - 2.2 * cs, t(13.5 * u, 600, 0.5, k.wtx.o(0.85)));
                    for w in 0..2u8 {
                        let (wx, wy) = Self::who_at(ccx, ccy, cs, w);
                        let lit = g.who == w;
                        //  (lit while the pointer is on her, too)
                        let lit_pic = lit || self.hot == Some(Zone::Who(w));
                        //  (dark behind her: the painting is not to show through)
                        c.rectc(wx, wy, CHIP * dot, CHIP * dot, 6.0 * dot, hex(0x0a0c18));
                        pic(c, wx, wy - jy, crate::atlas::WHO_CHIP[w as usize * 2 + lit_pic as usize]);
                        c.text(["Peek", "Akane"][w as usize], wx, wy + 0.86 * cs, t(12.5 * u, if lit { 800 } else { 600 }, 0.5, k.wtx.o(if lit { 1.0 } else { 0.6 })));
                    }
                } else {
                    c.text("an endless run, for fish", ccx, ccy - 1.6 * cs, t(13.5 * u, 600, 0.5, k.wtx.o(0.8)));
                }
            }
            if state == 2 || state == OVER {
                let still = state == OVER;
                let wave = |n: usize| if still { 0.0 } else { 3.0 * u * sd(time * 120.0 - n as f32 * 50.0) };
                c.text(if state == 2 { "PAUSED" } else { "GAME OVER" }, ccx, ccy - 2.25 * cs, TextOpts { outline: Some((2.5 * u, mix(deep, BLACK, 0.6))), letter_dy: Some(&wave), ..t(36.0 * u, 800, 0.5, k.wtx) });
            }
            let best = format!("best {}", crate::game::commas(g.best));
            if state == 2 {
                c.text(&best, ccx, ccy - 1.35 * cs, t(13.5 * u, 600, 0.5, k.wtx.o(0.8)));
            }
            if state == OVER {
                c.text(&g.final_text, ccx, ccy - 1.45 * cs, t(15.0 * u, 700, 0.5, k.wtx));
                let nb = g.newbest;
                let wave = |n: usize| if nb { 2.5 * u * sd(time * 260.0 - n as f32 * 60.0) } else { 0.0 };
                c.text(if nb { "a new best!" } else { &best }, ccx, ccy - 0.95 * cs, TextOpts { letter_dy: Some(&wave), ..t(13.0 * u, 800, 0.5, if nb { th.minthi } else { k.wtx.o(0.7) }) });
            }
            //  easy mode, on the title only, a row: a switch, its name, and what it does (only the switch is pressed)
            if state == TITLE {
                c.text("Easy mode", ccx - 74.0 * u, ccy + Self::EASY_Y * cs, t(13.5 * u, 600, 0.0, k.wtx));
                c.text("out of hearts restarts the land", ccx + 4.0 * u, ccy + Self::EASY_Y * cs, t(10.5 * u, 400, 0.0, k.wtx.o(0.7)));
                let on = self.easyk.x;
                pic(c, ccx - 105.0 * u, ccy + Self::EASY_Y * cs - jy, [28.0 * if on < 0.33 { 0.0 } else if on < 0.66 { 1.0 } else { 2.0 }, 2196.0, 28.0, 16.0]);
            }
            //  the button, and the key that does the same under it
            //  (for a finger it is drawn as big as a finger needs, whatever size the rest is: its pixels a whole number of the view's)
            let gy = Self::go_y(state, touch);
            let lit = if self.hot == Some(Zone::Go) || self.pressed == Some(Zone::Go) { 104.0 } else { 0.0 };
            if state == TITLE {
                let d = if touch { Self::go_dot(dot, cs) } else { dot };
                c.rectc(ccx, ccy + gy * cs, 102.0 * d, 24.0 * d, 12.0 * d, hex(0x0a0c18));
            }
            if touch {
                let gd = Self::go_dot(dot, cs);
                let (sw, sh) = (crate::atlas::SHEET_W, crate::atlas::SHEET_H);
                let (x, y) = (((ccx - 52.0 * gd) / dot).round() * dot, ((ccy + gy * cs - 13.0 * gd) / dot).round() * dot);
                c.image(x, y, 104.0 * gd, 26.0 * gd, [lit / sw, 2212.0 / sh, (lit + 104.0) / sw, 2238.0 / sh], 1.0);
                c.text(pk(state as usize, ["Play", "", "Go on", "Play again", "Go on", "Play again"]), ccx, ccy + gy * cs, t((13.0 * gd).max(16.0 * u), 600, 0.5, mint));
            } else {
                pic(c, ccx, ccy + gy * cs - jy, [lit, 2212.0, 104.0, 26.0]);
                c.text(pk(state as usize, ["Play", "", "Go on", "Play again", "Go on", "Play again"]), ccx, ccy + gy * cs, t(16.0 * u, 600, 0.5, mint));
            }
            if !touch {
                c.text("or press Enter", ccx, ccy + (gy + 0.6) * cs, t(11.0 * u, 400, 0.5, WHITE.o(0.6)));
            }
            //  the keys (not on the victory cards)
            for r in 0..if won { 0 } else if touch { 4 } else { 5 } {
                let y = ccy + if state == TITLE { 1.98 + r as f32 * if touch { 0.45 } else { 0.4 } } else { 1.2 + r as f32 * if touch { 0.5 } else { 0.42 } } * cs;
                c.text(pk(r, if touch { ["the arrows", "the up arrow", "hold it", "the jaws", ""] } else { ["← →", "Space", "hold it", "X or click", "Down"] }), ccx - 0.5 * cs, y, t(12.5 * u, 800, 1.0, k.wtx));
                c.text(pk(r, ["run", "jump: over a critter, or onto it", "to jump higher", if g.who == 1 { "slash with her sword" } else { "bite as a shark, or swing a bone" }, "drop through a ledge"]), ccx - 0.2 * cs, y, t(12.5 * u, 500, 0.0, k.wtx.o(0.82)));
            }
            c.pop();
            c.pop_alpha();
        }


        c.layer_end();
        c.clip_rect(fx0, fy0 + jy, fw, fh, pr);
        c.layer_draw();
        //  (a run begun: the title's painting fades off it)
        if !title && self.cover.x > 0.01 {
            self.painting(c, &k, self.cover.x);
        }
        c.unclip();
        c.rect_stroke(fx0 - 1.0, fy0 - 1.0 + jy, fw + 2.0, fh + 2.0, pr + 1.0, 1.2, ink.o(0.22));

        //  the other keys, as the launcher writes its own: each key in ink, what it does in the faint colour, a dot between them
        if let Some(f) = &self.fps {
            // (in the middle, clear of the thumbs, on a dark strip: it is to be read off a phone)
            c.rect(w / 2.0 - 150.0, h * 0.3 - 12.0, 300.0, 58.0, 6.0, BLACK.o(0.7));
            for (i, line) in f.lines().enumerate() {
                c.text(line, w / 2.0, h * 0.3 + i as f32 * 17.0, t(13.0, 700, 0.5, WHITE));
            }
        }
        if touch {
            let (at, d) = self.pads(w, h, &k);
            let (sw, sh) = (crate::atlas::SHEET_W, crate::atlas::SHEET_H);
            // a piece of the sheet, `pw` by `ph` of its pixels, its middle at (cx, cy)
            let piece = |c: &mut Canvas, cx: f32, cy: f32, sx: f32, sy: f32, pw: f32, ph: f32| {
                let (x, y) = (((cx - pw * d / 2.0) / dot).round() * dot, ((cy - ph * d / 2.0) / dot).round() * dot);
                c.image(x, y, pw * d, ph * d, [sx / sw, sy / sh, (sx + pw) / sw, (sy + ph) / sh], 1.0);
            };
            if g.state == PLAY {
                // left, right, jump, and bite when she has something to bite or swing with: each lit while it is held
                if g.airborne() {
                    //  (up; down, the same picture turned over; and the slash where jump was)
                    let on = |i: usize| if self.held[i] { 2442.0 } else { 2382.0 };
                    piece(c, at[0].0, at[0].1, 120.0, on(0), 60.0, 60.0);
                    let (x, y) = (((at[1].0 - 30.0 * d) / dot).round() * dot, ((at[1].1 - 30.0 * d) / dot).round() * dot);
                    c.image(x, y, 60.0 * d, 60.0 * d, [120.0 / sw, (on(1) + 59.5) / sh, 180.0 / sw, (on(1) + 0.5) / sh], 1.0);
                }
                for i in 0..4 {
                    if g.airborne() && i < 3 {
                        continue;
                    }
                    if i < 3 || g.p.shark > 0.0 || g.armed() {
                        let at = if g.airborne() { at[2] } else { at[i] };
                        piece(c, at.0, at.1, i as f32 * 60.0, if self.held[i] { 2442.0 } else { 2382.0 }, 60.0, 60.0);
                    }
                }
                piece(c, at[4].0, at[4].1, 0.0, 2502.0, 28.0, 28.0);
            }
            piece(c, at[5].0, at[5].1, if g.muted { 56.0 } else { 28.0 }, 2502.0, 28.0, 28.0);
            return;
        }
        let keys: &[(&str, &str)] = if bare { &[("P", "pause"), ("R", "start over"), ("M", "sound")] } else { &[("P", "pause"), ("R", "start over"), ("M", "sound"), ("Q", "close")] };
        let (gap, inner) = (12.0, 5.0);
        let dotw = c.text_width("·", 12.0, 400);
        let mut total = 0.0;
        let mut widths = Vec::new();
        for &(a, b) in keys {
            let (wa, wb) = (c.text_width(a, 11.5, 700), c.text_width(b, 11.5, 400));
            widths.push((wa, wb));
            total += wa + inner + wb;
        }
        total += (keys.len() - 1) as f32 * (dotw + 2.0 * gap);
        let mut x = w / 2.0 - total / 2.0;
        let y = h - bot / 2.0 - 3.0;
        for (i, &(a, b)) in keys.iter().enumerate() {
            if i > 0 {
                c.text("·", x, y, t(12.0, 400, 0.0, faint.o(0.7)));
                x += dotw + gap;
            }
            c.text(a, x, y, t(11.5, 700, 0.0, ink.o(0.75)));
            x += widths[i].0 + inner;
            c.text(b, x, y, t(11.5, 400, 0.0, faint.o(0.8)));
            x += widths[i].1 + gap;
        }
    }

    /// The title's painting, of whichever of them is chosen (one fades into the other), over the whole view, and a shade over its right for the words.
    fn painting(&self, c: &mut Canvas, k: &K, alpha: f32) {
        let K { cs, fx0, fy0, fw, fh, jy, .. } = *k;
        let akane = self.whom.x.clamp(0.0, 1.0);
        if akane < 0.995 {
            c.art(0, fx0, fy0 + jy, fw, fh, alpha);
        }
        c.art(1, fx0, fy0 + jy, fw, fh, alpha * akane);
        let (sx, night) = (fx0 + 7.6 * cs, hex(0x0a0c18));
        c.rect(sx, fy0 + jy, fx0 + fw - sx, fh, 0.0, Paint::Linear([sx, 0.0], [fx0 + fw, 0.0], &[(0.0, night.o(0.0)), (0.34, night.o(0.62 * alpha)), (1.0, night.o(0.84 * alpha))]));
    }

    /// The world, and what is written over it as she runs: all that is not a card.
    fn in_play(&mut self, c: &mut Canvas, g: &Game, k: &K) {
        let K { cs, u, fx0, fy0, fw, fh, jy, .. } = *k;
        let (time, touch) = (self.time, self.touch);
        crate::world::draw(c, self, g, k);
        //  dimmed under the card
        c.rect(fx0, fy0 + jy, fw, fh, 0.0, BLACK.o(0.42 * self.dim.x.clamp(0.0, 1.0)));

        let wx = |x: f32| fx0 + (x - g.cam) * cs;
        let wy = |y: f32| fy0 + (10.0 - y) * cs;
        let playing = g.state == PLAY;
        //  a fish eaten: a few small bubbles drifting up, and no more
        self.em[6].draw(c, &Particles { at: (wx(g.gx), wy(g.gy)), area: (0.4 * cs, 0.3 * cs), count: 7, life: (0.25, 0.5), speed: (15.0, 55.0), direction: -90.0, spread: 70.0, gravity: (0.0, -40.0), drag: 2.0, size: (3.0 * u, 1.0), colors: (WHITE, k.fishc), opacity: (0.7, 0.7), ..Default::default() }, time, false, Some(self.t_got));
        //  dust kicked up behind her feet as she runs, and a puff of it either side where she lands hard (the colour of the land's ground)
        let dustc = pk(g.bio as usize, [hex(0xd8e8c8), WHITE, k.sand, hex(0x8a6a70), hex(0x9aa8c8), k.dust]);
        let feet = (wx(g.p.x - 0.25 * g.p.dir), wy(g.p.y + 0.06));
        self.em[25].draw(c, &Particles { at: feet, area: (0.2 * cs, 0.05 * cs), count: 16, life: (0.25, 0.5), speed: (20.0, 70.0), direction: if g.p.dir > 0.0 { 200.0 } else { -20.0 }, spread: 30.0, gravity: (0.0, -40.0), drag: 2.0, size: (4.0 * u, 1.5 * u), colors: (dustc, dustc), opacity: (0.55, 0.0), shape: Shape::Square, ..Default::default() }, time, playing && g.p.on && g.p.vx.abs() > 5.0, None);
        self.em[26].draw(c, &Particles { at: (wx(g.p.x), wy(g.p.y + 0.05)), area: (0.5 * cs, 0.05 * cs), count: 18, life: (0.25, 0.55), speed: (60.0, 190.0), direction: -90.0, spread: 170.0, gravity: (0.0, 120.0), drag: 3.0, size: (4.5 * u, 1.5 * u), colors: (dustc, dustc), opacity: (0.6, 0.0), shape: Shape::Square, ..Default::default() }, time, false, Some(self.t_land));
        //  a second jump, off nothing: a ring of light under her
        self.em[27].draw(c, &Particles { at: (wx(g.p.x), wy(g.p.y + 0.1)), area: (0.5 * cs, 0.1 * cs), count: 26, life: (0.25, 0.6), speed: (80.0, 260.0), direction: 90.0, spread: 130.0, gravity: (0.0, 60.0), drag: 3.0, size: (5.0 * u, 1.5 * u), colors: (WHITE, hex(0xb48cff)), opacity: (0.95, 0.0), shape: Shape::Spark, glow: true, ..Default::default() }, time, false, Some(self.t_flew));
        //  what flies off a golden fish and a critter landed on, off something picked up, and off Peek while she has a star
        let pa = (wx(g.p.x), wy(g.p.y + 0.8));
        self.em[7].draw(c, &Particles { at: pa, area: (0.9 * cs, 1.4 * cs), count: 60, life: (0.3, 0.7), speed: (20.0, 90.0), gravity: (0.0, -60.0), size: (4.5 * u, 1.0), colors: (WHITE, k.goldc), shape: Shape::Spark, glow: true, ..Default::default() }, time, g.p.star > 0.0 && playing, None);
        self.em[8].draw(c, &Particles { at: pa, area: (0.6 * cs, 0.8 * cs), count: 110, life: (0.4, 1.0), speed: (90.0, 360.0), gravity: (0.0, 200.0), drag: 1.3, size: (5.0 * u, 1.0), colors: (WHITE, if g.p.star > 0.0 { k.goldc } else if g.who == 1 { hex(0xff3b4a) } else { k.nipc }), shape: Shape::Spark, glow: true, ..Default::default() }, time, false, Some(self.t_power));
        self.em[9].draw(c, &Particles { at: (wx(g.gx), wy(g.gy)), area: (0.3 * cs, 0.3 * cs), count: 90, life: (0.4, 1.0), speed: (80.0, 330.0), gravity: (0.0, 360.0), drag: 1.2, size: (5.0 * u, 1.0), colors: (WHITE, k.goldc), shape: Shape::Spark, glow: true, ..Default::default() }, time, false, Some(self.t_gold));
        //  and off a critter bitten: a great many sparks
        let sa = (wx(g.sx), wy(g.sy + 0.25));
        self.em[10].draw(c, &Particles { at: sa, area: (0.5 * cs, 0.5 * cs), count: 220, life: (0.5, 1.3), speed: (160.0, 640.0), gravity: (0.0, 520.0), drag: 1.1, size: (7.0 * u, 1.0), colors: (WHITE, k.goldc), shape: Shape::Spark, glow: true, ..Default::default() }, time, false, Some(self.t_boom));
        self.em[11].draw(c, &Particles { at: sa, area: (0.4 * cs, 0.4 * cs), count: 90, life: (0.4, 0.9), speed: (120.0, 420.0), gravity: (0.0, 300.0), drag: 1.4, size: (6.0 * u, 1.0), colors: (hex(0xff7a3a), hex(0xff2b4a)), shape: Shape::Spark, glow: true, ..Default::default() }, time, false, Some(self.t_boom));
        //  the bits of it, thrown high and falling
        self.em[12].draw(c, &Particles { at: sa, area: (0.6 * cs, 0.5 * cs), count: 70, life: (0.7, 1.4), speed: (220.0, 620.0), direction: -90.0, spread: 150.0, gravity: (0.0, 1300.0), size: (9.0 * u, 4.0 * u), colors: (hex(0x9aa3b5), hex(0x58b368)), shape: Shape::Square, ..Default::default() }, time, false, Some(self.t_boom));
        //  the dragon: a bone hit back (a crack of sparks), a hit in its mouth (sparks of fire), the dust of its slam, of its rising and
        //  of its fall, and the trail of a bone on its way back
        let (bone, bone_d, dust) = (hex(0xe2d4b6), hex(0xa8987e), hex(0xb8a682));
        let ha = (wx(g.hx), wy(g.hy));
        let hd = (wx(g.dhx), wy(g.dhy));
        self.em[14].draw(c, &Particles { at: ha, area: (0.3 * cs, 0.3 * cs), count: 50, life: (0.2, 0.5), speed: (160.0, 420.0), drag: 2.0, size: (5.0 * u, 1.0), colors: (WHITE, k.goldc), shape: Shape::Spark, glow: true, ..Default::default() }, time, false, Some(self.t_crack));
        self.em[15].draw(c, &Particles { at: hd, area: (0.8 * cs, 0.6 * cs), count: 60, life: (0.4, 1.0), speed: (150.0, 520.0), gravity: (0.0, 400.0), drag: 1.2, size: (4.0 * u, 1.0), colors: (hex(0xffd27a), hex(0xff5a2a)), shape: Shape::Spark, glow: true, ..Default::default() }, time, false, Some(self.t_dhit));
        if let Some(d) = &g.dragon {
            let foot = wy(2.0);
            self.em[17].draw(c, &Particles { at: (wx(d.x - 2.4), foot), area: (1.6 * cs, 0.2 * cs), count: 90, life: (0.5, 1.1), speed: (80.0, 300.0), direction: -100.0, spread: 120.0, gravity: (0.0, 300.0), drag: 1.5, size: (8.0 * u, 3.0 * u), colors: (dust, bone_d), ..Default::default() }, time, false, Some(self.t_slam));
            self.em[18].draw(c, &Particles { at: (wx(d.x + 0.5), foot), area: (6.0 * cs, 0.3 * cs), count: 140, life: (0.8, 1.8), speed: (40.0, 160.0), direction: -90.0, spread: 50.0, gravity: (0.0, 40.0), drag: 0.8, size: (9.0 * u, 4.0 * u), colors: (dust, bone_d), opacity: (0.8, 0.0), ..Default::default() }, time, d.phase == 1 && d.t < 2.2, None);
            self.em[19].draw(c, &Particles { at: (wx(d.x + 0.5), wy(4.0)), area: (6.0 * cs, 4.0 * cs), count: 200, life: (0.8, 1.6), speed: (60.0, 240.0), direction: -90.0, spread: 160.0, gravity: (0.0, 80.0), drag: 0.8, size: (12.0 * u, 5.0 * u), colors: (dust, hex(0x8f7f5e)), opacity: (0.85, 0.0), ..Default::default() }, time, d.phase == 3 && d.t > 1.2 && d.t < 3.0, None);
            self.em[23].draw(c, &Particles { at: (wx(d.x), wy(5.0)), area: (4.0 * cs, 4.0 * cs), count: 60, life: (0.8, 1.6), speed: (200.0, 600.0), direction: -90.0, spread: 140.0, gravity: (0.0, 1200.0), size: (5.0 * u, 3.0 * u), colors: (bone, bone_d), shape: Shape::Square, ..Default::default() }, time, false, Some(self.t_crumble));
        }
        let spikes = g.shots.iter().find(|s| s.k == 3).map(|s| (wx(s.x), wy(2.0)));
        self.em[21].draw(c, &Particles { at: spikes.unwrap_or((-999.0, -999.0)), area: (0.6 * cs, 0.1 * cs), count: 60, life: (0.3, 0.7), speed: (60.0, 200.0), direction: -60.0, spread: 60.0, gravity: (0.0, 500.0), size: (6.0 * u, 3.0 * u), colors: (dust, bone_d), ..Default::default() }, time, spikes.is_some() && playing, None);
        let back = g.shots.iter().find(|s| s.k == 4).map(|s| (wx(s.x), wy(s.y)));
        self.em[22].draw(c, &Particles { at: back.unwrap_or((-999.0, -999.0)), area: (0.2 * cs, 0.2 * cs), count: 80, life: (0.2, 0.45), speed: (10.0, 60.0), size: (6.0 * u, 1.0), colors: (WHITE, k.goldc), shape: Shape::Spark, glow: true, ..Default::default() }, time, back.is_some() && playing, None);

        // ── over the view: the hearts, the fish eaten, how far ──
        let dark = hex(0x101622);
        let dot = cs / TILE_PX; // one pixel of the view
        let pic = |c: &mut Canvas, x: f32, y: f32, at: [f32; 4]| crate::world::sprite(c, k, x, y + jy, at, false);
        for hh in 0..g.max_hearts.min(6) {
            let hf = hh as f32;
            let frame = if g.hearts > hh { 0.0 } else if g.hearts == hh && g.regen > 0.01 { 2.0 + (g.regen * 4.0).floor().min(3.0) } else { 1.0 };
            pic(c, fx0 + (0.62 + hf * 0.66) * cs + if g.hearts == hh { 0.06 * self.hpop.x * u } else { 0.0 }, fy0 + 0.62 * cs - if g.hearts == hh + 1 { 0.05 * self.hlp.x * u } else { 0.0 }, [frame * 18.0, 2180.0, 18.0, 16.0]);
        }
        //  (a fish eaten: the count hops, by whole pixels)
        let hop = ((0.03 * self.fpop.x).clamp(-0.2, 0.4) * 8.0).round() * dot;
        //  (Akane gathers flames, not fish; and under them her streak, while she has one)
        pic(c, fx0 + fw - 2.7 * cs, fy0 + 0.6 * cs - hop, if g.who == 1 { crate::atlas::A_FLAME[((time * 8.0) as usize) % 4] } else { [0.0, 858.0, 34.0, 22.0] });
        if g.who == 1 && g.combo >= 2 {
            c.text(&format!("streak ×{}", g.combo), fx0 + fw - 0.55 * cs, fy0 + 1.3 * cs, TextOpts { outline: Some((2.5 * u, dark)), ..t(14.0 * u, 800, 1.0, hex(0xff6a76)) });
        }
        c.text(&g.fish_n.to_string(), fx0 + fw - 1.95 * cs, fy0 + 0.6 * cs - hop, TextOpts { outline: Some((3.0 * u, dark)), ..t(21.0 * u, 800, 0.0, WHITE) });
        //  what she has picked up, and how long it lasts: a row each, under the hearts
        let (big, star, shark) = (g.p.big > 0.0, g.p.star > 0.0, g.p.shark > 0.0);
        let hbs = b01(big);
        let hbw = hbs + b01(star);
        let hbk = hbw + b01(g.p.wings > 0.0);
        let bar = |c: &mut Canvas, row: f32, amount: f32, col: Col| {
            c.rect(fx0 + 0.95 * cs, fy0 + (1.24 + 0.46 * row) * cs, 1.5 * cs, 0.14 * cs, 0.07 * cs, dark.o(0.55));
            c.rect(fx0 + 0.95 * cs, fy0 + (1.24 + 0.46 * row) * cs, 1.5 * cs * amount.clamp(0.0, 1.0), 0.14 * cs, 0.07 * cs, col);
        };
        if big {
            //  (Akane: not catnip but an oni's mask, and its bar red)
            if g.who == 1 {
                pic(c, fx0 + 0.62 * cs, fy0 + 1.3 * cs, crate::atlas::A_MASK_S[0]);
                bar(c, 0.0, g.bigt(), hex(0xff3b4a));
            } else {
                pic(c, fx0 + 0.62 * cs, fy0 + 1.3 * cs, [108.0, 2180.0, 16.0, 16.0]);
                bar(c, 0.0, g.bigt(), k.nipc);
            }
        }
        if star {
            pic(c, fx0 + 0.62 * cs, fy0 + (1.31 + 0.46 * hbs) * cs, [124.0, 2180.0, 16.0, 16.0]);
            bar(c, hbs, g.start(), k.goldc);
        }
        if g.p.wings > 0.0 {
            pic(c, fx0 + 0.62 * cs, fy0 + (1.31 + 0.46 * hbw) * cs, crate::atlas::I_BOOTS_S[0]);
            bar(c, hbw, g.wingt(), hex(0xb48cff));
        }
        if g.who == 1 {
            //  Akane: her sword, always there to slash with; and with the red katana, how long it lasts
            let y = fy0 + (1.31 + 0.46 * hbk) * cs;
            pic(c, fx0 + 0.62 * cs, y, crate::atlas::A_SMALL[0]);
            if shark {
                bar(c, hbk, g.sharkt(), hex(0xff3b4a));
                c.text(if touch { "tap  long slash" } else { "X or click  long slash" }, fx0 + 2.6 * cs, y, TextOpts { outline: Some((2.5 * u, dark)), ..t(12.0 * u, 800, 0.0, WHITE.o(1.0 - 0.65 * g.spent())) });
            } else {
                c.text(if touch { "tap  slash" } else { "X or click  slash" }, fx0 + 0.95 * cs, y, TextOpts { outline: Some((2.5 * u, dark)), ..t(12.0 * u, 800, 0.0, WHITE.o(1.0 - 0.65 * g.spent())) });
            }
            //  (a swing at nothing: the wait before the next, running down under the words)
            if g.spent() > 0.0 {
                c.rect(fx0 + 0.95 * cs, y + 0.2 * cs, 1.6 * cs * g.spent(), 3.0 * u, 1.5 * u, hex(0xff6a76));
            }
            //  (and in the air how she flies, as the fight begins)
            if let Some(d) = g.dragon.as_ref().filter(|d| g.airborne() && (d.phase == 1 || (d.phase == 2 && d.t < 9.0))) {
                let o = if d.phase == 1 { 1.0 } else { (9.0 - d.t).min(1.0) };
                c.text(if touch { "the arrows  up and down" } else { "Up and Down  fly" }, fx0 + 0.95 * cs, y + 0.5 * cs, TextOpts { outline: Some((2.5 * u, dark.o(o))), ..t(12.0 * u, 800, 0.0, k.goldc.o(o)) });
                c.text("hit the bones back", fx0 + 0.95 * cs, y + 0.92 * cs, TextOpts { outline: Some((2.5 * u, dark.o(o))), ..t(12.0 * u, 800, 0.0, k.goldc.o(o)) });
            }
        } else if shark {
            pic(c, fx0 + 0.62 * cs, fy0 + (1.31 + 0.46 * hbk) * cs, [140.0, 2180.0, 16.0, 16.0]);
            bar(c, hbk, g.sharkt(), hex(0x6fb7e8));
            c.text(if touch { "tap  bite" } else { "X or click  bite" }, fx0 + 2.6 * cs, fy0 + (1.31 + 0.46 * hbk) * cs, TextOpts { outline: Some((2.5 * u, dark)), ..t(12.0 * u, 800, 0.0, WHITE) });
        }
        if g.p.club {
            let row = hbk + b01(shark);
            let y = fy0 + (1.31 + 0.46 * row) * cs;
            //  (the club that is swung, turned to lie across, at half its size: its grip is the middle of its picture, its head 53 to the right)
            let r = crate::atlas::D_CLUB[4];
            let (w, h) = (r[2] * 0.5 * dot, r[3] * 0.5 * dot);
            let gx = fx0 + 0.62 * cs - 8.0 * dot;
            c.image(gx - w / 2.0, y + jy - h / 2.0, w, h, [r[0] / crate::atlas::SHEET_W, r[1] / crate::atlas::SHEET_H, (r[0] + r[2]) / crate::atlas::SHEET_W, (r[1] + r[3]) / crate::atlas::SHEET_H], 1.0);
            c.text(if touch { "tap  swing" } else { "X or click  swing" }, fx0 + 1.25 * cs, y, TextOpts { outline: Some((2.5 * u, dark)), ..t(12.0 * u, 800, 0.0, WHITE) });
        }
        //  the dragon's life, a red bar across the top, with its name under it (the part just lost shows pale, and drains); else how far
        match g.dragon.as_ref().filter(|d| (1..=3).contains(&d.phase)) {
            Some(d) => {
                let rise = if d.phase == 1 { (d.t / 2.2).min(1.0) } else { 1.0 };
                let have = d.hp.max(0) as f32 / d.max as f32;
                //  (hit: the whole bar flashes white, twice, quickly)
                let since = time - self.t_dhit;
                let flash = if since < 0.3 { if since < 0.08 || (0.15..0.23).contains(&since) { 1.0 } else { 0.0 } } else { 0.0 };
                let (bw, bh) = (((8.4 * cs) / dot).round() * dot, ((0.3 * cs) / dot).round() * dot);
                let jolt = if time - self.t_dhit < 0.35 { (sd(time * 4000.0) * 2.0).round() * dot } else { 0.0 };
                let (bx, by) = (((fx0 + fw / 2.0 - bw / 2.0) / dot).round() * dot + jolt, fy0 + 0.46 * cs);
                c.rect(bx - 2.0 * dot, by - 2.0 * dot, bw + 4.0 * dot, bh + 4.0 * dot, 0.0, dark.o(0.85));
                c.rect(bx, by, bw * rise, bh, 0.0, hex(0x3a0a12));
                let w = ((bw * have * rise) / dot).round() * dot;
                c.rect(bx, by, w, bh, 0.0, hex(0xd8203a));
                c.rect(bx, by, w, 2.0 * dot, 0.0, hex(0xff7080));
                c.rect(bx, by + bh - 2.0 * dot, w, 2.0 * dot, 0.0, hex(0x9a1028));
                if flash > 0.0 {
                    c.rect(bx, by, w, bh, 0.0, WHITE.o(flash));
                }
                c.text("THE BONE DRAGON", fx0 + fw / 2.0 + jolt, by + bh + 0.3 * cs, TextOpts { outline: Some((2.5 * u, dark)), ..t(12.0 * u, 800, 0.5, hex(0xffd0c8)) });
            }
            None => {
                c.text(&format!("{} m", g.dist()), fx0 + fw / 2.0, fy0 + 0.6 * cs, TextOpts { outline: Some((3.0 * u, dark)), ..t(17.0 * u, 800, 0.5, WHITE) });
            }
        }
        //  (in a browser there is no bar over the view for the clock: it is in the view's corner)
        if self.bare && state_shows_clock(g.state) {
            c.text(&clock_text(g.clock), fx0 + fw - 0.45 * cs, fy0 + fh - 0.5 * cs, TextOpts { outline: Some((2.5 * u, dark)), ..t(13.0 * u, 800, 1.0, WHITE) });
        }

        //  the song that has just started, at the foot of the view: it shows a while and goes
        if self.song_t < 4.5 && !self.song.is_empty() {
            let o = (self.song_t * 4.0).clamp(0.0, 1.0) * ((4.5 - self.song_t) * 2.0).clamp(0.0, 1.0);
            // (clear of what the thumbs press)
            let (nx, ny) = (fx0 + if touch { 6.4 } else { 0.5 } * cs, fy0 + fh - 0.5 * cs);
            c.push_alpha(o);
            // (a note: the typeface has none)
            let q = 13.0 * u;
            pic(c, nx + 0.3 * q, ny - jy, [156.0, 2180.0, 16.0, 16.0]);
            c.text(&self.song, nx + 1.05 * q, ny, TextOpts { outline: Some((2.5 * u, dark)), ..t(13.0 * u, 700, 0.0, WHITE) });
            c.pop_alpha();
        }

        //  a shout over the view: it rises and goes
        let popt = g.pop_t;
        if popt < 1.3 {
            let o = (popt * 12.0).clamp(0.0, 1.0) * ((1.3 - popt) * 3.0).clamp(0.0, 1.0);
            c.push_alpha(o);
            c.text(&g.pop, fx0 + fw / 2.0, fy0 + 3.2 * cs - 40.0 * u * popt.clamp(0.0, 1.4), TextOpts { outline: Some((3.0 * u, dark)), ..t(30.0 * u * (1.0 + 0.35 * (1.0 - popt * 5.0).clamp(0.0, 1.0)), 800, 0.5, WHITE) });
            c.pop_alpha();
        }
    }
}

fn state_shows_clock(state: u8) -> bool {
    state != TITLE
}

impl Scene {
    /// The cards that say the dragon is beaten: the first time VICTORY! (and on to round two), the second YOU WIN! with the time the run took.
    /// Rays of gold turning behind big gold letters, confetti falling; the button and its key are the card's own, under them.
    fn victory(&mut self, c: &mut Canvas, g: &Game, k: &K) {
        let K { cs, u, fx0, fy0, fw, time, th, .. } = *k;
        let (ccx, ccy) = (fx0 + fw / 2.0, fy0 + 4.6 * cs);
        let dark = hex(0x101622);
        let gold = k.goldc;
        let since = (time - self.t_win).max(0.0);
        let (rx, ry) = (ccx, ccy - 2.4 * cs);
        for i in 0..16 {
            let a = time * 10.0 + i as f32 * 22.5;
            c.line(rx, ry, rx + 11.0 * cs * cd(a), ry + 11.0 * cs * sd(a), 0.8 * cs, gold.o(if i % 2 == 0 { 0.16 } else { 0.07 }));
        }
        c.ellipse(rx, ry, 2.6 * cs, gold.o(0.12));
        c.rect(fx0 + 0.6 * cs, ccy - 3.45 * cs, fw - 1.2 * cs, 6.3 * cs, 0.3 * cs, dark.o(0.35));
        let pop = (since * 2.5).clamp(0.0, 1.0);
        let grow = 1.0 + 0.6 * (1.0 - pop) * (1.0 - pop);
        let wave = |n: usize| 6.0 * u * sd(time * 220.0 - n as f32 * 45.0);
        let (title, sub) = if g.state == VICTORY { ("VICTORY!", if g.who == 1 { "the Bone Dragon is cut to pieces" } else { "the Bone Dragon falls to bits" }) } else { ("YOU WIN!", "the Bone Dragon is dust, for good") };
        let ts = 66.0 * u * grow;
        for (w, o) in [(16.0 * u, 0.1), (9.0 * u, 0.16), (4.0 * u, 0.24)] {
            c.text(title, ccx, ry + 5.0 * u, TextOpts { outline: Some((w, BLACK.o(o))), letter_dy: Some(&wave), ..t(ts, 800, 0.5, BLACK.o(0.0)) });
        }
        c.text(title, ccx, ry, TextOpts { size: ts, weight: 800, ax: 0.5, paint: Paint::Linear([0.0, ry - 0.6 * cs], [0.0, ry + 0.6 * cs], &[(0.0, hex(0xfff6c0)), (0.45, gold), (1.0, hex(0xff8a3a))]), outline: Some((3.0 * u, hex(0x5a2a10))), letter_dy: Some(&wave) });
        c.text(sub, ccx, ccy - 1.35 * cs, TextOpts { outline: Some((2.5 * u, dark)), ..t(15.0 * u, 700, 0.5, WHITE) });
        c.text(&format!("time  {}", clock_text(g.clock)), ccx, ccy - 0.78 * cs, TextOpts { outline: Some((3.0 * u, dark)), ..t(19.0 * u, 800, 0.5, gold) });
        if g.state == VICTORY {
            c.text("next: the meadow again, with more critters, and no stars", ccx, ccy + 1.25 * cs, TextOpts { outline: Some((2.5 * u, dark)), ..t(12.5 * u, 600, 0.5, WHITE.o(0.9)) });
            if g.new_who {
                //  (the first time ever: there is someone new to run)
                c.text("Akane the oni will run for you now: choose her on the title", ccx, ccy + 1.75 * cs, TextOpts { outline: Some((2.5 * u, dark)), ..t(12.5 * u, 800, 0.5, gold) });
            }
        } else {
            c.text(&g.final_text, ccx, ccy + 1.25 * cs, TextOpts { outline: Some((2.5 * u, dark)), ..t(14.0 * u, 700, 0.5, WHITE) });
            let line = if g.newbest_time { "a new best time!".to_string() } else { format!("best time {}", clock_text(g.best_time)) };
            let nb = g.newbest_time;
            let wave2 = |n: usize| if nb { 2.5 * u * sd(time * 260.0 - n as f32 * 60.0) } else { 0.0 };
            c.text(&line, ccx, ccy + 1.75 * cs, TextOpts { outline: Some((2.5 * u, dark)), letter_dy: Some(&wave2), ..t(13.5 * u, 800, 0.5, if nb { th.minthi } else { WHITE.o(0.75) }) });
        }
        //  confetti
        self.em[20].draw(c, &Particles { at: (ccx, fy0 - 6.0), area: (fw, 6.0), count: 160, life: (2.0, 3.6), speed: (60.0, 200.0), direction: 90.0, spread: 50.0, gravity: (0.0, 140.0), drag: 0.4, size: (6.0 * u, 4.0 * u), colors: (gold, hex(0xff6ea8)), shape: Shape::Square, ..Default::default() }, time, true, None);
    }
}

// ── the things drawn in more than one place ──
