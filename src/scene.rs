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
    pub off: Col,
    pub alert: Col,
}
impl Default for Theme {
    fn default() -> Self {
        Theme { ink: hex(0xe0e6f2), faint: hex(0xd9e0ea), mint: hex(0xfed6e1), minthi: hex(0xfff0f4), tint: hex(0x253f5f), deep: hex(0x142334), off: hex(0x4e647f), alert: hex(0xebaaba) }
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
    pub soil: Col,
    pub grass: Col,
    pub dk: Col,
    pub soil_i: Col,
    pub snow: Col,
    pub soil_s: Col,
    pub sand: Col,
    pub soil_c: Col,
    pub crust: Col,
    pub rockf: Col,
    pub soil_t: Col,
    pub deck: Col,
    pub soil_w: Col,
    pub dust: Col,
    pub bonec: Col,
    pub boned: Col,
    pub stonec: Col,
    pub woodc: Col,
    pub neon_a: Col,
    pub neon_b: Col,
    pub hill: Col,
    pub mntc: Col,
    pub trunkc: Col,
    pub leafc: Col,
    pub leafd: Col,
    pub firc: Col,
    pub cacf: Col,
    pub cacc: Col,
    pub fishc: Col,
    pub goldc: Col,
    pub watc: Col,
    pub lavc: Col,
    pub lavh: Col,
    pub cushc: Col,
    pub nipc: Col,
    pub rain: Col,
    pub heartc: Col,
    pub bunc: Col,
    pub bund: Col,
    pub vacc: Col,
    pub vacd: Col,
    pub cucc: Col,
    pub cucd: Col,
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
            hot: None, pressed: None, song: String::new(), song_t: 9.0,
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
        let (top, bot) = (54.0, 30.0);
        let cs = ((w - 28.0) / 18.0).min((h - top - bot - 12.0) / 10.0).floor().max(10.0); // a tile
        let u = cs / 48.0;
        let fx0 = (w / 2.0 - 9.0 * cs).round(); // the view
        let fy0 = (top + (h - top - bot - 10.0 * cs) / 2.0).round();
        let nt = self.nt.x;
        let bi = [0.0, self.bi[1].x, self.bi[2].x, self.bi[3].x, self.bi[4].x, self.bi[5].x];
        let time = self.time;
        let sky_a0 = mix(hex(0x2c4f8a), hex(0x0a1024), nt);
        let sky_b0 = mix(hex(0x7fb4e6), hex(0x1f3358), nt);
        // the cave: dark, and red from below; the city: night, violet below; the wasteland: dust
        let sky_a = mix(mix(mix(sky_a0, hex(0x100810), 0.94 * bi[3]), hex(0x0a0524), 0.95 * bi[4]), hex(0x55493c), 0.9 * bi[5]);
        let sky_b = mix(mix(mix(mix(mix(sky_b0, hex(0xeef7ff), 0.45 * bi[1]), hex(0xffdca0), 0.45 * bi[2]), hex(0x54181a), 0.92 * bi[3]), hex(0x6a1a7c), 0.92 * bi[4]), hex(0xcdb083), 0.9 * bi[5]);
        let soil = hex(0x2b4a5e);
        let grass = hex(0x63e6a0);
        let dk = hex(0x141c2c); // outlines
        let bonec = mix(hex(0xe9dfc6), sky_b, 0.5); // the wasteland's giants' bones, far off
        let hill0 = mix(sky_b, grass, 0.3);
        let hill1 = mix(hill0, mix(sky_b, hex(0xf2f8ff), 0.7), bi[1]);
        let hill = mix(mix(mix(mix(hill1, mix(sky_b, hex(0xe0b56c), 0.6), bi[2]), mix(sky_b, hex(0x1c0e14), 0.7), bi[3]), mix(sky_b, hex(0x120a26), 0.8), bi[4]), mix(sky_b, hex(0x6f5c48), 0.55), bi[5]);
        let mnt0 = mix(sky_b, hex(0x5f7fb8), 0.5);
        let mnt1 = mix(mnt0, mix(sky_b, hex(0xc4d6ee), 0.75), bi[1]);
        let mntc = mix(mix(mnt1, mix(sky_b, hex(0xc9703a), 0.6), bi[2]), mix(sky_b, hex(0x7d6a56), 0.55), bi[5]);
        let leafc = mix(grass, sky_b, 0.22);
        let lavc = hex(0xff6a2a);
        let bunc = hex(0x9aa3b5); // the dust bunny
        let vacc = hex(0x39424f); // the robot vacuum
        let cucc = hex(0x58b368); // the cucumber
        K {
            w, h, top, bot, cs, u, fx0, fy0, fw: 18.0 * cs, fh: 10.0 * cs,
            wc: 22.0 * 1.0,
            pr: 16.0 * u,
            jy: self.shk.x * 0.05,
            time, cam: g.cam, nt, bi, th, sky_a, sky_b, soil, grass, dk,
            soil_i: mix(soil, hex(0xbfe0ff), 0.68), // ice: pale blue under snow
            snow: mix(grass, WHITE, 0.88),
            soil_s: mix(soil, hex(0xe2b46a), 0.72), // desert: sand, a paler crust on it
            sand: mix(grass, hex(0xf6dc9a), 0.88),
            soil_c: mix(soil, hex(0x2e1c24), 0.86), // the cave: dark rock, a scorched crust on it
            crust: mix(grass, hex(0x86646a), 0.9),
            rockf: mix(hex(0x2a1820), sky_b, 0.22), // its far rock
            soil_t: mix(soil, hex(0x171d2e), 0.88), // the city: dark plating, a steel deck on it
            deck: mix(grass, hex(0x7c8aa6), 0.9),
            soil_w: mix(soil, hex(0x6e5c4c), 0.84), // the wasteland: dead earth, pale dust on it
            dust: mix(grass, hex(0xcbbd9f), 0.9),
            bonec,
            boned: mix(bonec, hex(0x3a2c20), 0.35),
            stonec: mix(hex(0x3e3630), sky_b, 0.22), // its standing stones
            woodc: mix(hex(0x1e1612), sky_b, 0.12), // and the black wood of its crosses
            neon_a: hex(0x35e8ff),
            neon_b: hex(0xff2bd6),
            hill, mntc,
            trunkc: mix(hex(0x5a4636), sky_b, 0.25),
            leafc,
            leafd: mix(leafc, BLACK, 0.18),
            firc: mix(hex(0x2f6a5c), sky_b, 0.2),
            cacf: mix(hex(0x4fb07a), sky_b, 0.3),
            cacc: hex(0x4fb07a),
            fishc: hex(0xffb86b),
            goldc: hex(0xffd84a),
            watc: hex(0x5cc8ff),
            lavc,
            lavh: mix(lavc, hex(0xfff2a0), 0.75),
            cushc: hex(0xff7aa8),
            nipc: hex(0x63e6a0),
            // the star's colours, going round
            rain: rgb(0.6 + 0.4 * sd(time * 500.0), 0.6 + 0.4 * sd(time * 500.0 + 120.0), 0.6 + 0.4 * sd(time * 500.0 + 240.0)),
            heartc: hex(0xff5c7a),
            bunc,
            bund: mix(bunc, BLACK, 0.3),
            vacc,
            vacd: mix(vacc, BLACK, 0.4),
            cucc,
            cucd: mix(cucc, BLACK, 0.35),
            wtx: WHITE, // words on the card
        }
    }

    /// What is under the pointer.
    pub fn zone_at(&self, x: f32, y: f32, w: f32, h: f32, g: &Game) -> Option<Zone> {
        let k = self.k(w, h, g);
        let (cs, u) = (k.cs, k.u);
        let (ccx, ccy) = (k.fx0 + k.fw / 2.0, k.fy0 + 4.6 * cs);
        let inside = |cx: f32, cy: f32, bw: f32, bh: f32| (x - cx).abs() <= bw / 2.0 && (y - cy).abs() <= bh / 2.0;
        if inside(w - 30.0, k.top / 2.0 + 1.0, 34.0, 34.0) {
            return Some(Zone::Close);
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
        if y < k.top {
            return Some(Zone::Move);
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
        c.rect(0.0, 0.0, w, h, wc, col);

        // ── the top: its name, and the cross ──
        c.text("PEEK RUN", 22.0, top / 2.0 + 2.0, t(15.0, 800, 0.0, ink.o(0.85)));
        if g.muted {
            c.text("sound off", w - 58.0, top / 2.0 + 2.0, t(11.0, 600, 1.0, faint));
        }
        let xh = self.xh.x.clamp(0.0, 1.0);
        let (xx, xy) = (w - 30.0, top / 2.0 + 1.0);
        c.rectc(xx, xy, 30.0, 30.0, 15.0, th.alert.o(0.85 * xh));
        c.line(xx - 5.0, xy - 5.0, xx + 5.0, xy + 5.0, 2.0, mix(ink, WHITE, xh));
        c.line(xx + 5.0, xy - 5.0, xx - 5.0, xy + 5.0, 2.0, mix(ink, WHITE, xh));

        // ── the view ──
        c.rect(fx0 - 7.0, fy0 - 7.0 + jy, fw + 14.0, fh + 14.0, pr + 5.0, deep.o(0.3));
        c.clip_rect(fx0, fy0 + jy, fw, fh, pr);
        crate::world::draw(c, self, g, &k);
        //  dimmed under the card
        c.rect(fx0, fy0 + jy, fw, fh, 0.0, BLACK.o(0.42 * self.dim.x.clamp(0.0, 1.0)));
        c.unclip();
        c.rect_stroke(fx0 - 1.0, fy0 - 1.0 + jy, fw + 2.0, fh + 2.0, pr + 1.0, 1.2, ink.o(0.22));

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
        for hh in 0..g.max_hearts.min(6) {
            let hf = hh as f32;
            heart(c, &k, fx0 + (0.62 + hf * 0.66) * cs + if g.hearts == hh { 0.06 * self.hpop.x * u } else { 0.0 }, fy0 + 0.62 * cs - if g.hearts == hh + 1 { 0.05 * self.hlp.x * u } else { 0.0 }, 0.21 * cs, g.hearts > hh, if g.hearts == hh { g.regen } else { 0.0 });
        }
        let fs = 1.0 + (0.03 * self.fpop.x).clamp(-0.2, 0.4);
        c.push_scale(fx0 + fw - 1.9 * cs, fy0 + 0.6 * cs, fs, fs);
        fish(c, &k, fx0 + fw - 2.5 * cs, fy0 + 0.6 * cs, 0.24 * cs, k.fishc, 0.0);
        c.text(&g.fish_n.to_string(), fx0 + fw - 1.95 * cs, fy0 + 0.6 * cs, TextOpts { outline: Some((3.0 * u, dark)), ..t(21.0 * u, 800, 0.0, WHITE) });
        c.pop();
        //  what she has picked up, and how long it lasts: a row each, under the hearts
        let (big, star, shark) = (g.p.big > 0.0, g.p.star > 0.0, g.p.shark > 0.0);
        let hbs = b01(big);
        let hbk = hbs + b01(star);
        let bar = |c: &mut Canvas, row: f32, amount: f32, col: Col| {
            c.rect(fx0 + 0.95 * cs, fy0 + (1.24 + 0.46 * row) * cs, 1.5 * cs, 0.14 * cs, 0.07 * cs, dark.o(0.55));
            c.rect(fx0 + 0.95 * cs, fy0 + (1.24 + 0.46 * row) * cs, 1.5 * cs * amount.clamp(0.0, 1.0), 0.14 * cs, 0.07 * cs, col);
        };
        if big {
            nip(c, &k, fx0 + 0.62 * cs, fy0 + 1.3 * cs, 0.2 * cs);
            bar(c, 0.0, g.bigt(), k.nipc);
        }
        if star {
            star_face(c, &k, fx0 + 0.62 * cs, fy0 + (1.32 + 0.46 * hbs) * cs, 0.2 * cs);
            bar(c, hbs, g.start(), k.goldc);
        }
        if shark {
            shark_icon(c, &k, fx0 + 0.62 * cs, fy0 + (1.31 + 0.46 * hbk) * cs, 0.22 * cs);
            bar(c, hbk, g.sharkt(), hex(0x6fb7e8));
            c.text("X or click  bite", fx0 + 2.6 * cs, fy0 + (1.31 + 0.46 * hbk) * cs, TextOpts { outline: Some((2.5 * u, dark)), ..t(12.0 * u, 800, 0.0, WHITE) });
        }
        c.text(&format!("{} m", g.dist()), fx0 + fw / 2.0, fy0 + 0.6 * cs, TextOpts { outline: Some((3.0 * u, dark)), ..t(17.0 * u, 800, 0.5, WHITE) });

        //  the song that has just started, at the foot of the view: it shows a while and goes
        if self.song_t < 4.5 && !self.song.is_empty() {
            let o = (self.song_t * 4.0).clamp(0.0, 1.0) * ((4.5 - self.song_t) * 2.0).clamp(0.0, 1.0);
            let (nx, ny) = (fx0 + 0.5 * cs, fy0 + fh - 0.5 * cs);
            c.push_alpha(o);
            // (a note: the typeface has none)
            let q = 13.0 * u;
            for (col, grow) in [(dark, 2.5 * u), (WHITE, 0.0)] {
                c.oval(nx + 0.22 * q, ny + 0.3 * q, 0.2 * q + grow, 0.15 * q + grow, col);
                c.line(nx + 0.38 * q, ny + 0.28 * q, nx + 0.38 * q, ny - 0.4 * q, 0.09 * q + 2.0 * grow, col);
                c.fill(Pa::at(nx + 0.38 * q, ny - 0.44 * q).m(-grow, -grow).c(0.3 * q + grow, 0.12 * q + grow, 0.22 * q, -0.3 * q).l(0.24 * q, 0.2 * q + grow).c(-grow, 0.12 * q + grow, 0.16 * q, -0.02 * q).z(), col);
            }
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
            c.push_move(0.0, 18.0 * (1.0 - ovk));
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
            //  easy mode, on the title only, as a Settings row: its name, what it does, with the shell's own switch at its left (only the switch
            //  is pressed)
            if state == TITLE {
                c.text("Easy mode", ccx - 88.0 * u, ccy - 0.78 * cs, t(13.5 * u, 600, 0.0, k.wtx));
                c.text("out of hearts restarts the land", ccx - 10.0 * u, ccy - 0.78 * cs, t(10.5 * u, 400, 0.0, k.wtx.o(0.7)));
                switch(c, &k, ccx - 100.0 * u, ccy - 0.78 * cs, self.easyk.x, b01(self.pressed == Some(Zone::Easy)), mint);
            }
            //  the button: the shell's pill, and the key that does the same under it
            pill(c, &k, ccx, ccy - 0.05 * cs, 136.0 * u, 32.0 * u, b01(self.hot == Some(Zone::Go)), self.pill.x);
            c.text(pk(state as usize, ["Play", "", "Go on", "Play again"]), ccx, ccy - 0.05 * cs, t(16.0 * u, 600, 0.5, mint));
            c.text("or press Enter", ccx, ccy + 0.55 * cs, t(11.0 * u, 400, 0.5, WHITE.o(0.6)));
            //  the keys
            for r in 0..4 {
                let y = ccy + (1.2 + r as f32 * 0.5) * cs;
                c.text(pk(r, ["← →", "Space", "hold it", "X or click"]), ccx - 0.5 * cs, y, t(12.5 * u, 800, 1.0, k.wtx));
                c.text(pk(r, ["run", "jump: over a critter, or onto it", "to jump higher", "bite, once she is a shark"]), ccx - 0.2 * cs, y, t(12.5 * u, 500, 0.0, k.wtx.o(0.82)));
            }
            c.pop();
            c.pop_alpha();
        }

        //  the other keys, as the launcher writes its own: each key in ink, what it does in the faint colour, a dot between them
        let keys = [("P", "pause"), ("R", "start over"), ("M", "sound"), ("Q", "close")];
        let (gap, inner) = (12.0, 5.0);
        let dotw = c.text_width("·", 12.0, 400);
        let mut total = 0.0;
        let mut widths = Vec::new();
        for (a, b) in keys {
            let (wa, wb) = (c.text_width(a, 11.5, 700), c.text_width(b, 11.5, 400));
            widths.push((wa, wb));
            total += wa + inner + wb;
        }
        total += (keys.len() - 1) as f32 * (dotw + 2.0 * gap);
        let mut x = w / 2.0 - total / 2.0;
        let y = h - bot / 2.0 - 3.0;
        for (i, (a, b)) in keys.into_iter().enumerate() {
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

/// The shell's own switch (as Settings draws it, and Vetris): its right edge at rx.
fn switch(c: &mut Canvas, k: &K, rx: f32, cy: f32, kk: f32, press: f32, acc: Col) {
    let (u, ink) = (k.u, k.th.ink);
    let sm = (4.0 * kk * (1.0 - kk)).clamp(0.0, 1.0);
    let sw = (34.0 + 4.0 * kk) * u;
    let scx = rx - sw / 2.0;
    let sl = scx - sw / 2.0;
    let skx = sl + 11.0 * u + kk * (sw - 22.0 * u);
    let skw = (17.0 + 9.0 * sm + 7.0 * press) * u;
    let skh = (17.0 - 3.0 * sm - 2.0 * press) * u;
    let k01 = kk.clamp(0.0, 1.0);
    let cr = (11.0 - 2.0 * kk) * u;
    c.shadow(sl, cy - 11.0 * u, sw, 22.0 * u, cr, 0.0, 0.0, 10.0 * u * k01, acc.o(0.48 * k01));
    c.rectc(scx, cy, sw, 22.0 * u, cr, mix(k.th.off, acc, k01));
    c.rect_stroke(sl + 0.6, cy - 11.0 * u + 0.6, sw - 1.2, 22.0 * u - 1.2, cr, 1.0, WHITE.o(0.16 * k01 * 0.6));
    c.clip_rect(sl, cy - 11.0 * u, sw, 22.0 * u, cr);
    c.rect(sl - 6.0 * u, cy - 18.0 * u, sw + 12.0 * u, 9.0 * u, 0.0, BLACK.o(0.55 * (1.0 - kk) * 0.5));
    c.rect(sl - 6.0 * u, cy - 15.0 * u, sw + 12.0 * u, 5.0 * u, 0.0, BLACK.o(0.55 * (1.0 - kk) * 0.45));
    c.rect(sl, cy + 9.5 * u, sw, 1.5 * u, 0.0, ink.o(0.12 * (1.0 - kk)));
    let gr = (6.0 + 8.0 * kk + 4.0 * sm) * u;
    let go = 0.22 * kk + 0.28 * sm;
    c.ellipse(skx, cy, gr * 1.3, ink.o(go * 0.28));
    c.ellipse(skx, cy, gr * 0.95, ink.o(go * 0.34));
    c.ellipse(skx, cy, gr * 0.62, ink.o(go * 0.4));
    for i in 0..8 {
        c.rectc(sl + (4.5 + 5.0 * i as f32 - (kk - 0.5) * 9.0) * u, cy, 1.2 * u, 9.0 * u, 0.6 * u, ink.o(0.24 * sm));
    }
    //  the pencil's hatching, up to the knob, while it is on
    for i in 0..9 {
        let hx = sl + 6.6 * u + i as f32 * (sw - 13.2 * u) / 8.0;
        c.line(hx + 0.5 * u * sd(i as f32 * 132.0), cy - 7.0 * u, hx - 0.8 * u, cy + 7.0 * u, 0.9 * u, ink.o(0.2 * kk * ((skx - hx) / (4.0 * u) + 0.5).clamp(0.0, 1.0)));
    }
    c.unclip();
    //  its outline, in pencil
    c.rectc_stroke(scx, cy, sw, 22.0 * u, 11.0 * u, 1.3 * u, ink.o(0.6));
    c.rectc_stroke(scx + 0.35 * u, cy + 0.28 * u, sw, 22.0 * u, 11.0 * u, 0.9 * u, ink.o(0.2));
    c.shadow(skx - skw / 2.0, cy - skh / 2.0, skw, skh, skh / 2.0, 0.0, 2.0 * u, 5.0 * u, BLACK.o(0.26));
    c.rectc(skx, cy, skw, skh, (8.5 - 2.0 * k01 - 1.5 * sm) * u, ink);
}

/// The shell's pill (a verb), as Vetris and Settings draw it: a veil, a crooked double outline in pencil that is redrawn under the pointer.
fn pill(c: &mut Canvas, k: &K, cx: f32, cy: f32, w: f32, h: f32, hot: f32, a: f32) {
    let (u, ink) = (k.u, k.th.ink);
    let fr = if a > 0.02 { (k.time * 5.0).floor() } else { 0.0 };
    let jt = (0.18 + 0.25 * a) * u;
    let (x0, x1, y0, y1) = (cx - w / 2.0, cx + w / 2.0, cy - h / 2.0, cy + h / 2.0);
    let r = h / 2.0;
    let fo = 0.26 + 0.12 * hot;
    let o = (3.0 * fo).clamp(0.0, 1.0);
    c.rectc(cx, cy, w, h, r, k.th.mint.o(fo));
    let j = |m: f32, n: f32| jt * sd(fr * m + n);
    let outline = |b: f32| {
        Pa::at(0.0, 0.0)
            .m(x0 + r + j(57.0, b), y0 + j(62.0, b + 60.0))
            .l(x1 - r + j(64.0, b + 100.0), y0 + j(69.0, b + 160.0))
            .c(x1 + j(71.0, b + 200.0), y0 + r + j(76.0, b + 260.0), x1 + j(72.0, b + 300.0), y0 + j(77.0, b + 360.0))
            .l(x1 + j(47.0, b + 400.0), y1 - r + j(52.0, b + 460.0))
            .c(x1 - r + j(48.0, b + 500.0), y1 + j(53.0, b + 560.0), x1 + j(54.0, b + 600.0), y1 + j(59.0, b + 660.0))
            .l(x0 + r + j(66.0, b + 700.0), y1 + j(51.0, b + 760.0))
            .c(x0 + j(58.0, b + 800.0), y1 - r + j(63.0, b + 860.0), x0 + j(49.0, b + 900.0), y1 + j(55.0, b + 960.0))
            .l(x0 + j(61.0, b + 1000.0), y0 + r + j(46.0, b + 1060.0))
            .c(x0 + r + j(57.0, b), y0 + j(62.0, b + 60.0), x0 + j(68.0, b + 1100.0), y0 + j(73.0, b + 1160.0))
    };
    c.stroke(outline(71000.0), 1.3 * u, ink.o(0.6 * o));
    c.push_move(0.35 * u, 0.28 * u);
    c.stroke(outline(72000.0), 0.9 * u, ink.o(0.2 * o));
    c.pop();
}

/// A fish, its nose to the left: `q` its size, `col` its colour, `ph` where its tail is in its wag (degrees). A forked tail with rays, a fin on
/// its back and one at its side, a pale belly, scales, a gill, a mouth, and a round eye with a glint.
pub fn fish(c: &mut Canvas, k: &K, x: f32, y: f32, q: f32, col: Col, ph: f32) {
    let u = k.u;
    let fd = mix(col, BLACK, 0.28);
    let fl = mix(col, WHITE, 0.55);
    let wg = 0.12 * q * sd(ph);
    //  the tail
    c.fill(Pa::at(x + 0.9 * q, y).m(-0.2 * q, 0.0).l(0.85 * q, -0.72 * q + wg).c(0.85 * q, 0.72 * q + wg, 0.35 * q, wg).z(), fd);
    c.line(x + 1.05 * q, y - 0.08 * q, x + 1.5 * q, y - 0.4 * q + wg, 1.1 * u, col.o(0.8));
    c.line(x + 1.05 * q, y + 0.08 * q, x + 1.5 * q, y + 0.4 * q + wg, 1.1 * u, col.o(0.8));
    //  the fin on its back
    c.fill(Pa::at(x + 0.1 * q, y - 0.6 * q).m(-0.55 * q, 0.1 * q).c(0.6 * q, 0.12 * q, 0.3 * q, -0.62 * q).z(), fd);
    //  the body, its belly, and the light on its back
    c.oval(x, y, q * 1.15, q * 0.72, col);
    c.oval(x - 0.05 * q, y + 0.26 * q, 0.8 * q * 1.12, 0.8 * q * 0.42, fl.o(0.6));
    c.oval(x - 0.2 * q, y - 0.36 * q, 0.5 * q * 1.4, 0.5 * q * 0.3, WHITE.o(0.4));
    //  scales, and the gill
    for i in 0..5 {
        c.ring(x + pk(i, [0.12, 0.48, -0.06, 0.3, 0.66]) * q, y + pk(i, [-0.14, -0.14, 0.1, 0.1, 0.1]) * q, 0.15 * q, 0.15 * q, 1.1 * u, fd.o(0.45));
    }
    c.stroke(Pa::at(x - 0.34 * q, y).m(0.0, -0.36 * q).c(0.0, 0.34 * q, 0.24 * q, 0.0), 1.4 * u, fd);
    //  the fin at its side
    c.fill(Pa::at(x + 0.05 * q, y + 0.22 * q).m(-0.1 * q, 0.0).c(0.45 * q, 0.34 * q, 0.3 * q, 0.02 * q).c(-0.1 * q, 0.0, 0.05 * q, 0.3 * q).z(), fd.o(0.85));
    //  the face
    c.ellipse(x - 0.62 * q, y - 0.12 * q, 0.21 * q, WHITE);
    c.ellipse(x - 0.66 * q, y - 0.1 * q, 0.12 * q, hex(0x1a1a1a));
    c.ellipse(x - 0.7 * q, y - 0.15 * q, 0.045 * q, WHITE);
    c.line(x - 1.1 * q, y + 0.14 * q, x - 0.9 * q, y + 0.2 * q, 1.3 * u, hex(0x1a1a1a).o(0.7));
}

const STAR: [(f32, f32); 10] = [(0.0, -1.0), (0.265, -0.364), (0.951, -0.309), (0.428, 0.139), (0.588, 0.809), (0.0, 0.45), (-0.588, 0.809), (-0.428, 0.139), (-0.951, -0.309), (-0.265, -0.364)];
fn star_path(x: f32, y: f32, q: f32) -> Pa {
    let mut p = Pa::at(x, y).m(STAR[0].0 * q, STAR[0].1 * q);
    for (sx, sy) in &STAR[1..] {
        p = p.l(sx * q, sy * q);
    }
    p.z()
}

/// A star with a face, `q` from its middle to a point.
pub fn star_face(c: &mut Canvas, k: &K, x: f32, y: f32, q: f32) {
    let u = k.u;
    c.fill(star_path(x, y, q), k.goldc);
    c.stroke(star_path(x, y, q), 1.4 * u, mix(k.goldc, hex(0xa85a00), 0.7));
    c.fill(star_path(x - 0.1 * q, y - 0.12 * q, 0.42 * q), WHITE.o(0.55));
    c.oval(x - 0.2 * q, y + 0.02 * q, 0.09 * q, 0.135 * q, hex(0x1a1a1a));
    c.oval(x + 0.2 * q, y + 0.02 * q, 0.09 * q, 0.135 * q, hex(0x1a1a1a));
    c.stroke(Pa::at(x, y + 0.26 * q).m(-0.12 * q, 0.0).c(0.12 * q, 0.0, 0.0, 0.12 * q), 1.5 * u, hex(0x1a1a1a));
}

/// A plain star, for a burst of them.
pub fn spark5(c: &mut Canvas, k: &K, x: f32, y: f32, q: f32, col: Col) {
    c.fill(star_path(x, y, q), col);
    c.stroke(star_path(x, y, q), 1.2 * k.u, mix(col, hex(0xa85a00), 0.6));
}

/// A small shark, its nose to the right: a fin on its back, a forked tail, a pale belly, gills, an eye and a grin of teeth.
pub fn shark_icon(c: &mut Canvas, k: &K, x: f32, y: f32, q: f32) {
    let u = k.u;
    let sc = hex(0x6f93b5);
    let sdk = mix(sc, BLACK, 0.3);
    c.fill(Pa::at(x - 0.8 * q, y).m(0.1 * q, 0.0).l(-0.55 * q, -0.6 * q).l(-0.3 * q, 0.0).l(-0.55 * q, 0.5 * q).z(), sdk);
    c.fill(Pa::at(x - 0.1 * q, y - 0.4 * q).m(-0.35 * q, 0.05 * q).l(-0.15 * q, -0.6 * q).l(0.35 * q, 0.05 * q).z(), sdk);
    c.oval(x, y, q, q * 0.52, sc);
    c.oval(x + 0.1 * q, y + 0.2 * q, 0.8 * q, 0.8 * q * 0.32, WHITE.o(0.85));
    c.ring(x, y, q, q * 0.52, 1.2 * u, sdk);
    for g in 0..3 {
        let gf = g as f32;
        c.line(x + (0.05 + 0.13 * gf) * q, y - 0.2 * q, x + 0.13 * gf * q, y + 0.12 * q, 1.1 * u, sdk);
    }
    c.ellipse(x + 0.6 * q, y - 0.14 * q, 0.09 * q, hex(0x1a1a1a));
    c.fill(Pa::at(x + 0.55 * q, y + 0.16 * q).m(-0.3 * q, 0.0).l(-0.22 * q, 0.14 * q).l(-0.14 * q, 0.0).l(-0.06 * q, 0.14 * q).l(0.02 * q, 0.0).l(0.1 * q, 0.14 * q).l(0.18 * q, 0.0).l(0.26 * q, 0.12 * q).l(0.32 * q, 0.0).z(), WHITE);
    c.line(x + 0.25 * q, y + 0.16 * q, x + 0.9 * q, y + 0.14 * q, 1.2 * u, hex(0x1a1a1a));
}

/// A sprig of catnip: a stalk, three pairs of toothed leaves, and a spike of small purple flowers.
pub fn nip(c: &mut Canvas, k: &K, x: f32, y: f32, q: f32) {
    let u = k.u;
    let nd = mix(k.nipc, BLACK, 0.3);
    c.stroke(Pa::at(x, y).m(0.0, 0.95 * q).c(0.04 * q, -0.5 * q, -0.12 * q, 0.2 * q), 0.12 * q, nd);
    for l in 0..6 {
        let s = (l % 2) as f32 * 2.0 - 1.0;
        let ly = y + (0.55 - 0.36 * (l / 2) as f32) * q;
        let lw = (0.62 - 0.1 * (l / 2) as f32) * q;
        c.fill(Pa::at(x, ly).m(0.0, 0.0).c(s * lw, -0.22 * q, s * lw * 0.45, -0.42 * q).c(0.0, 0.0, s * lw * 0.6, 0.16 * q).z(), k.nipc);
        c.stroke(Pa::at(x, ly).m(0.0, 0.0).c(s * lw, -0.22 * q, s * lw * 0.45, -0.42 * q).c(0.0, 0.0, s * lw * 0.6, 0.16 * q), 1.1 * u, nd);
        c.line(x, ly, x + s * lw * 0.8, ly - 0.17 * q, u, nd);
    }
    for f in 0..5 {
        let m = (f % 2) as f32;
        c.ellipse(x + 0.04 * q + (m - 0.5) * 0.2 * q, y - (0.5 + 0.13 * f as f32) * q, (0.13 - 0.012 * f as f32) * q, mix(hex(0xb48cff), WHITE, 0.25 * m));
    }
}

/// A heart: `q` its size, `on` when it is still Peek's; `fill`: one on its way back, which fills from the foot.
fn heart(c: &mut Canvas, k: &K, x: f32, y: f32, q: f32, on: bool, fill: f32) {
    let shape = |c: &mut Canvas, col: Col| {
        c.fill(Pa::at(x, y).circle(-0.5 * q, -0.3 * q, 0.58 * q).circle(0.5 * q, -0.3 * q, 0.58 * q).m(-1.04 * q, -0.05 * q).l(1.04 * q, -0.05 * q).l(0.0, 1.05 * q).z(), col);
    };
    c.push_alpha(if on { 1.0 } else { 0.22 });
    shape(c, if on { k.heartc } else { k.th.ink });
    if on {
        c.ellipse(x - 0.6 * q, y - 0.45 * q, 0.18 * q, WHITE.o(0.6));
    }
    c.pop_alpha();
    if fill > 0.01 && !on {
        c.push_alpha(0.75);
        c.clip_rect(x - 1.2 * q, y + 1.1 * q - 2.05 * q * fill, 2.4 * q, 2.05 * q * fill, 0.0);
        shape(c, k.heartc);
        c.unclip();
        c.pop_alpha();
    }
}
