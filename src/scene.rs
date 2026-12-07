//! What is seen: the window, the view, what is over it, the card. It draws what the game says (game.rs) and knows none of its rules. The world is
//! measured in tiles (the view is 18 wide and 10 high, `cs` pixels each), x to the right and y up from the foot of the view; `cam` is the tile at
//! its left edge.

use crate::canvas::*;
use crate::fx::{Emitter, Particles, Shape, Spring};
use crate::game::{Ev, Game, OVER, PLAY, TITLE};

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
    View,
}

/// What a finger presses, where there are no keys.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pad {
    Stick,
    Jump,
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
    /// Which of them are held now: the stick, (nothing), jump, bite.
    pub held: [bool; 4],
    /// The stick: how far it is pushed, -1 to 1.
    pub knob: f32,
    /// A test's (?fps): how fast it is drawn, written in the corner.
    pub fps: Option<String>,
}

impl Scene {
    pub fn new() -> Scene {
        Scene {
            time: 0.0, theme: Theme::default(),
            shk: Spring::new(0.0, 420.0, 13.0), lsq: Spring::new(0.0, 300.0, 16.0), joy: Spring::over(0.0, 0.9), fpop: Spring::new(0.0, 160.0, 14.0),
            hpop: Spring::new(0.0, 160.0, 12.0), dim: Spring::calm(1.0), ovk: Spring::lively(1.0), nt: Spring::over(0.0, 2.0), bi: [Spring::over(0.0, 2.0); 6],
            bg: Spring::new(0.0, 140.0, 11.0), sk: Spring::quick(0.0), hlp: Spring::new(0.0, 200.0, 10.0), bng: Spring::new(0.0, 260.0, 9.0),
            chp: Spring::over(0.0, 0.26), sb: Spring::over(1.0, 0.52), bm: Spring::over(1.0, 0.7), easyk: Spring::lively(0.0), xh: Spring::quick(0.0),
            pill: Spring::calm(0.0), t_got: -1.0, t_gold: -1.0, t_power: -1.0, t_boom: -1.0, em: (0..16).map(|i| Emitter::new(i * 7 + 3)).collect(),
            hot: None, pressed: None, song: String::new(), song_t: 9.0, bare: false, touch: false, held: [false; 4], knob: 0.0, fps: None,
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
                self.shk.impulse(300.0);
                self.hpop.impulse(9.0);
            }
            Ev::Land => self.lsq.impulse(5.0),
            Ev::Jumped => self.lsq.impulse(-4.0),
            Ev::Stomp => {
                self.lsq.impulse(-3.0);
                self.sb.jump(0.0, 1.0);
            }
            Ev::Chomp => self.chp.jump(1.0, 0.0),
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
        self.nt.target = g.nite;
        for i in 1..6 {
            self.bi[i].target = b01(g.bio as usize == i);
        }
        self.bg.target = b01(g.p.big > 0.0);
        self.sk.target = b01(g.p.star > 0.0);
        self.easyk.target = b01(g.easy);
        self.xh.target = b01(self.hot == Some(Zone::Close));
        self.pill.target = b01(self.hot == Some(Zone::Go));
        for s in [&mut self.shk, &mut self.lsq, &mut self.joy, &mut self.fpop, &mut self.hpop, &mut self.dim, &mut self.ovk, &mut self.nt, &mut self.bg, &mut self.sk, &mut self.hlp, &mut self.bng, &mut self.chp, &mut self.sb, &mut self.bm, &mut self.easyk, &mut self.xh, &mut self.pill] {
            s.step(dt);
        }
        for s in self.bi.iter_mut() {
            s.step(dt);
        }
    }

    /// Something is still moving: the next frame is wanted soon.
    pub fn lively(&self, g: &Game) -> bool {
        g.state == PLAY || g.state == TITLE || (self.ovk.x - self.ovk.target).abs() > 0.002 || self.shk.x.abs() > 0.05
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
        let grass = hex(0x63e6a0);
        let lavc = hex(0xff6a2a);
        let bunc = hex(0x9aa3b5); // the dust bunny
        K {
            w, h, top, bot, cs, u, fx0, fy0, fw: 18.0 * cs, fh: 10.0 * cs,
            wc: 22.0 * 1.0,
            pr: 16.0 * u,
            jy: self.shk.x * 0.05,
            time, cam: (g.cam * TILE_PX).round() / TILE_PX, nt, bi, th, sky_a, sky_b, grass,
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

    /// What is under the pointer.
    pub fn zone_at(&self, x: f32, y: f32, w: f32, h: f32, g: &Game) -> Option<Zone> {
        let k = self.k(w, h, g);
        let (cs, u) = (k.cs, k.u);
        let (ccx, ccy) = (k.fx0 + k.fw / 2.0, k.fy0 + 4.6 * cs);
        let inside = |cx: f32, cy: f32, bw: f32, bh: f32| (x - cx).abs() <= bw / 2.0 && (y - cy).abs() <= bh / 2.0;
        if !self.bare && inside(w - 30.0, k.top / 2.0 + 1.0, 34.0, 34.0) {
            return Some(Zone::Close);
        }
        let gd = Self::go_dot(cs / TILE_PX, cs);
        if g.state != PLAY && self.touch && inside(ccx, ccy + 0.12 * cs, 104.0 * gd + 24.0, 26.0 * gd + 14.0) {
            return Some(Zone::Go);
        }
        if g.state != PLAY && inside(ccx, ccy - 0.05 * cs, 136.0 * u, 32.0 * u) {
            return Some(Zone::Go);
        }
        if g.state == TITLE && inside(ccx - 100.0 * u - 19.0 * u, ccy - 0.78 * cs, 44.0 * u, 28.0 * u) {
            return Some(Zone::Easy);
        }
        if g.state == PLAY && g.p.shark > 0.0 && x >= k.fx0 && x < k.fx0 + k.fw && y >= k.fy0 && y < k.fy0 + k.fh {
            return Some(Zone::View);
        }
        if !self.bare && y < k.top {
            return Some(Zone::Move);
        }
        None
    }

    /// Where what a finger presses is drawn: the middle of the stick (at rest), (the same), of jump, bite, the pause and the sound, and how
    /// big one pixel of them is. The stick stays where it is: its plate is 60 pixels across, as jump and bite are, and its knob leans 15 either way;
    /// the two small ones are 28.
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
        ([(lx, y), (lx, y), (jx, y), (jx - 68.0 * d, y - 14.0 * d), (sx, sy), (sx - 34.0 * d, sy)], d)
    }

    /// What a finger at (x, y) presses. The stick is the whole left of the page, and jump the whole right of it: a thumb need not look.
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
        if g.p.shark > 0.0 && near(3, 36.0) {
            return Some(Pad::Bite);
        }
        if x < w * 0.4 {
            return Some(Pad::Stick);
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
            let xh = self.xh.x.clamp(0.0, 1.0);
            let (xx, xy) = (w - 30.0, top / 2.0 + 1.0);
            c.rectc(xx, xy, 30.0, 30.0, 15.0, th.alert.o(0.85 * xh));
            c.line(xx - 5.0, xy - 5.0, xx + 5.0, xy + 5.0, 2.0, mix(ink, WHITE, xh));
            c.line(xx + 5.0, xy - 5.0, xx - 5.0, xy + 5.0, 2.0, mix(ink, WHITE, xh));
        }

        // ── the view ──
        c.rect(fx0 - 7.0, fy0 - 7.0 + jy, fw + 14.0, fh + 14.0, pr + 5.0, deep.o(0.3));
        //  All that is in it is pixel graphics: drawn small (a tile 37 pixels and a third, so that Peek's pixels are its own) and shown big.
        c.layer_begin(fx0, fy0 + jy, fw, fh * VIEW_PX.1 as f32 / (10.0 * TILE_PX), VIEW_PX.0, VIEW_PX.1);
        crate::world::draw(c, self, g, &k);
        //  dimmed under the card
        c.rect(fx0, fy0 + jy, fw, fh, 0.0, BLACK.o(0.42 * self.dim.x.clamp(0.0, 1.0)));

        let wx = |x: f32| fx0 + (x - g.cam) * cs;
        let wy = |y: f32| fy0 + (10.0 - y) * cs;
        let playing = g.state == PLAY;
        //  a fish eaten: a few small bubbles drifting up, and no more
        self.em[6].draw(c, &Particles { at: (wx(g.gx), wy(g.gy)), area: (0.4 * cs, 0.3 * cs), count: 7, life: (0.25, 0.5), speed: (15.0, 55.0), direction: -90.0, spread: 70.0, gravity: (0.0, -40.0), drag: 2.0, size: (3.0 * u, 1.0), colors: (WHITE, k.fishc), opacity: (0.7, 0.7), ..Default::default() }, time, false, Some(self.t_got));
        //  what flies off a golden fish and a critter landed on, off something picked up, and off Peek while she has a star
        let pa = (wx(g.p.x), wy(g.p.y + 0.8));
        self.em[7].draw(c, &Particles { at: pa, area: (0.9 * cs, 1.4 * cs), count: 60, life: (0.3, 0.7), speed: (20.0, 90.0), gravity: (0.0, -60.0), size: (4.5 * u, 1.0), colors: (WHITE, k.goldc), shape: Shape::Spark, glow: true, ..Default::default() }, time, g.p.star > 0.0 && playing, None);
        self.em[8].draw(c, &Particles { at: pa, area: (0.6 * cs, 0.8 * cs), count: 110, life: (0.4, 1.0), speed: (90.0, 360.0), gravity: (0.0, 200.0), drag: 1.3, size: (5.0 * u, 1.0), colors: (WHITE, if g.p.star > 0.0 { k.goldc } else { k.nipc }), shape: Shape::Spark, glow: true, ..Default::default() }, time, false, Some(self.t_power));
        self.em[9].draw(c, &Particles { at: (wx(g.gx), wy(g.gy)), area: (0.3 * cs, 0.3 * cs), count: 90, life: (0.4, 1.0), speed: (80.0, 330.0), gravity: (0.0, 360.0), drag: 1.2, size: (5.0 * u, 1.0), colors: (WHITE, k.goldc), shape: Shape::Spark, glow: true, ..Default::default() }, time, false, Some(self.t_gold));
        //  and off a critter bitten: a great many sparks
        let sa = (wx(g.sx), wy(g.sy + 0.25));
        self.em[10].draw(c, &Particles { at: sa, area: (0.5 * cs, 0.5 * cs), count: 220, life: (0.5, 1.3), speed: (160.0, 640.0), gravity: (0.0, 520.0), drag: 1.1, size: (7.0 * u, 1.0), colors: (WHITE, k.goldc), shape: Shape::Spark, glow: true, ..Default::default() }, time, false, Some(self.t_boom));
        self.em[11].draw(c, &Particles { at: sa, area: (0.4 * cs, 0.4 * cs), count: 90, life: (0.4, 0.9), speed: (120.0, 420.0), gravity: (0.0, 300.0), drag: 1.4, size: (6.0 * u, 1.0), colors: (hex(0xff7a3a), hex(0xff2b4a)), shape: Shape::Spark, glow: true, ..Default::default() }, time, false, Some(self.t_boom));
        //  the bits of it, thrown high and falling
        self.em[12].draw(c, &Particles { at: sa, area: (0.6 * cs, 0.5 * cs), count: 70, life: (0.7, 1.4), speed: (220.0, 620.0), direction: -90.0, spread: 150.0, gravity: (0.0, 1300.0), size: (9.0 * u, 4.0 * u), colors: (hex(0x9aa3b5), hex(0x58b368)), shape: Shape::Square, ..Default::default() }, time, false, Some(self.t_boom));

        // ── over the view: the hearts, the fish eaten, how far ──
        let dark = hex(0x101622);
        let dot = cs / TILE_PX; // one pixel of the view
        let pic = |c: &mut Canvas, x: f32, y: f32, at: [f32; 4]| crate::world::sprite(c, &k, x, y + jy, at, false);
        for hh in 0..g.max_hearts.min(6) {
            let hf = hh as f32;
            let frame = if g.hearts > hh { 0.0 } else if g.hearts == hh && g.regen > 0.01 { 2.0 + (g.regen * 4.0).floor().min(3.0) } else { 1.0 };
            pic(c, fx0 + (0.62 + hf * 0.66) * cs + if g.hearts == hh { 0.06 * self.hpop.x * u } else { 0.0 }, fy0 + 0.62 * cs - if g.hearts == hh + 1 { 0.05 * self.hlp.x * u } else { 0.0 }, [frame * 18.0, 2180.0, 18.0, 16.0]);
        }
        //  (a fish eaten: the count hops, by whole pixels)
        let hop = ((0.03 * self.fpop.x).clamp(-0.2, 0.4) * 8.0).round() * dot;
        pic(c, fx0 + fw - 2.7 * cs, fy0 + 0.6 * cs - hop, [0.0, 858.0, 34.0, 22.0]);
        c.text(&g.fish_n.to_string(), fx0 + fw - 1.95 * cs, fy0 + 0.6 * cs - hop, TextOpts { outline: Some((3.0 * u, dark)), ..t(21.0 * u, 800, 0.0, WHITE) });
        //  what she has picked up, and how long it lasts: a row each, under the hearts
        let (big, star, shark) = (g.p.big > 0.0, g.p.star > 0.0, g.p.shark > 0.0);
        let hbs = b01(big);
        let hbk = hbs + b01(star);
        let bar = |c: &mut Canvas, row: f32, amount: f32, col: Col| {
            c.rect(fx0 + 0.95 * cs, fy0 + (1.24 + 0.46 * row) * cs, 1.5 * cs, 0.14 * cs, 0.07 * cs, dark.o(0.55));
            c.rect(fx0 + 0.95 * cs, fy0 + (1.24 + 0.46 * row) * cs, 1.5 * cs * amount.clamp(0.0, 1.0), 0.14 * cs, 0.07 * cs, col);
        };
        if big {
            pic(c, fx0 + 0.62 * cs, fy0 + 1.3 * cs, [108.0, 2180.0, 16.0, 16.0]);
            bar(c, 0.0, g.bigt(), k.nipc);
        }
        if star {
            pic(c, fx0 + 0.62 * cs, fy0 + (1.31 + 0.46 * hbs) * cs, [124.0, 2180.0, 16.0, 16.0]);
            bar(c, hbs, g.start(), k.goldc);
        }
        if shark {
            pic(c, fx0 + 0.62 * cs, fy0 + (1.31 + 0.46 * hbk) * cs, [140.0, 2180.0, 16.0, 16.0]);
            bar(c, hbk, g.sharkt(), hex(0x6fb7e8));
            c.text(if touch { "tap  bite" } else { "X or click  bite" }, fx0 + 2.6 * cs, fy0 + (1.31 + 0.46 * hbk) * cs, TextOpts { outline: Some((2.5 * u, dark)), ..t(12.0 * u, 800, 0.0, WHITE) });
        }
        c.text(&format!("{} m", g.dist()), fx0 + fw / 2.0, fy0 + 0.6 * cs, TextOpts { outline: Some((3.0 * u, dark)), ..t(17.0 * u, 800, 0.5, WHITE) });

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

        // ── the card over the view: the title, a pause, the end ──
        let ovk = self.ovk.x;
        let (ccx, ccy) = (fx0 + fw / 2.0, fy0 + 4.6 * cs);
        let (cw, ch) = (8.6 * cs, 6.6 * cs);
        let state = g.state;
        if ovk > 0.02 {
            c.push_alpha(ovk.clamp(0.0, 1.0));
            c.push_move(0.0, (18.0 * (1.0 - ovk) / dot).round() * dot);
            let (bx, by) = (ccx - cw / 2.0, ccy - ch / 2.0);
            c.rect(bx, by, cw, ch, pr, mix(tint, BLACK, 0.6).o(0.84));
            c.rect_stroke(bx, by, cw, ch, pr, 1.2, ink.o(0.16));

            let dark_out = mix(deep, BLACK, 0.6);
            if state == TITLE {
                let wave = |n: usize| 5.0 * u * sd(time * 150.0 - n as f32 * 42.0);
                let (ty, ts) = (ccy - 2.25 * cs, 44.0 * u);
                let sh = 14.0 * u;
                let shc = BLACK;
                for (grow, o) in [(sh * 0.9, 0.1), (sh * 0.55, 0.14), (sh * 0.25, 0.2)] {
                    c.text("PEEK RUN", ccx, ty + 4.0 * u, TextOpts { outline: Some((grow, shc.o(o))), letter_dy: Some(&wave), ..t(ts, 800, 0.5, shc.o(0.0)) });
                }
                c.text("PEEK RUN", ccx, ty, TextOpts { size: ts, weight: 800, ax: 0.5, paint: Paint::Linear([ccx - 3.0 * cs, 0.0], [ccx + 3.0 * cs, 0.0], &[(0.0, k.fishc), (0.5, k.goldc), (1.0, k.grass)]), outline: Some((2.5 * u, dark_out)), letter_dy: Some(&wave) });
                c.text("an endless run, for fish", ccx, ccy - 1.35 * cs, t(13.5 * u, 600, 0.5, k.wtx.o(0.8)));
            }
            if state >= 2 {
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
                c.text("Easy mode", ccx - 88.0 * u, ccy - 0.78 * cs, t(13.5 * u, 600, 0.0, k.wtx));
                c.text("out of hearts restarts the land", ccx - 10.0 * u, ccy - 0.78 * cs, t(10.5 * u, 400, 0.0, k.wtx.o(0.7)));
                let on = self.easyk.x;
                pic(c, ccx - 119.0 * u, ccy - 0.78 * cs - jy, [28.0 * if on < 0.33 { 0.0 } else if on < 0.66 { 1.0 } else { 2.0 }, 2196.0, 28.0, 16.0]);
            }
            //  the button, and the key that does the same under it
            //  (for a finger it is drawn as big as a finger needs, whatever size the rest is: its pixels a whole number of the view's)
            let lit = if self.hot == Some(Zone::Go) || self.pressed == Some(Zone::Go) { 104.0 } else { 0.0 };
            if touch {
                let gd = Self::go_dot(dot, cs);
                let (sw, sh) = (crate::atlas::SHEET_W, crate::atlas::SHEET_H);
                let (x, y) = (((ccx - 52.0 * gd) / dot).round() * dot, ((ccy + 0.12 * cs - 13.0 * gd) / dot).round() * dot);
                c.image(x, y, 104.0 * gd, 26.0 * gd, [lit / sw, 2212.0 / sh, (lit + 104.0) / sw, 2238.0 / sh], 1.0);
                c.text(pk(state as usize, ["Play", "", "Go on", "Play again"]), ccx, ccy + 0.12 * cs, t((13.0 * gd).max(16.0 * u), 600, 0.5, mint));
            } else {
                pic(c, ccx, ccy - 0.05 * cs - jy, [lit, 2212.0, 104.0, 26.0]);
                c.text(pk(state as usize, ["Play", "", "Go on", "Play again"]), ccx, ccy - 0.05 * cs, t(16.0 * u, 600, 0.5, mint));
            }
            if !touch {
                c.text("or press Enter", ccx, ccy + 0.55 * cs, t(11.0 * u, 400, 0.5, WHITE.o(0.6)));
            }
            //  the keys
            for r in 0..4 {
                let y = ccy + (1.2 + r as f32 * 0.5) * cs;
                c.text(pk(r, if touch { ["the stick", "the arrow", "hold it", "the jaws"] } else { ["← →", "Space", "hold it", "X or click"] }), ccx - 0.5 * cs, y, t(12.5 * u, 800, 1.0, k.wtx));
                c.text(pk(r, ["run", "jump: over a critter, or onto it", "to jump higher", "bite, once she is a shark"]), ccx - 0.2 * cs, y, t(12.5 * u, 500, 0.0, k.wtx.o(0.82)));
            }
            c.pop();
            c.pop_alpha();
        }


        c.layer_end();
        c.clip_rect(fx0, fy0 + jy, fw, fh, pr);
        c.layer_draw();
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
            let mut piece = |cx: f32, cy: f32, sx: f32, sy: f32, pw: f32, ph: f32| {
                let (x, y) = (((cx - pw * d / 2.0) / dot).round() * dot, ((cy - ph * d / 2.0) / dot).round() * dot);
                c.image(x, y, pw * d, ph * d, [sx / sw, sy / sh, (sx + pw) / sw, (sy + ph) / sh], 1.0);
            };
            if playing {
                // the stick: its plate, and the knob as far over as the thumb has pushed
                let (bx, by) = at[0];
                piece(bx, by, 0.0, 2382.0, 60.0, 60.0);
                piece(bx + self.knob.clamp(-1.0, 1.0) * 15.0 * d, by, if self.held[0] { 60.0 } else { 0.0 }, 2442.0, 60.0, 60.0);
                for i in 2..4 {
                    if i < 3 || g.p.shark > 0.0 {
                        piece(at[i].0, at[i].1, i as f32 * 60.0, if self.held[i] { 2442.0 } else { 2382.0 }, 60.0, 60.0);
                    }
                }
                piece(at[4].0, at[4].1, 0.0, 2502.0, 28.0, 28.0);
            }
            piece(at[5].0, at[5].1, if g.muted { 56.0 } else { 28.0 }, 2502.0, 28.0, 28.0);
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
}

// ── the things drawn in more than one place ──
