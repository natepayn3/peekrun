//! Akane's fight with the Bone Dragon: in the air, the way of the old shooting games. It bursts out of the ground on its wings; she is
//! lifted off her feet and the land drops away under the two of them, and from there it goes by below while it flies ahead of her, facing her.
//! She goes up and down (and a little forward and back), what it shoots comes at her from the right, and what of it is bone she sends back
//! into its mouth with her sword, as Peek does on the ground. Its fire is not to be hit, only kept clear of.
//!
//! What it does, one thing at a time, always bones between one thing of fire and the next (so there is always something to hit): it
//! spits bones; a fan of fire; a stream of it, its head swinging up and down, that comes as a wave; hurt, it has balls of fire that burst
//! into rings, a flight right across the view through a lane that glows first, and a beam of fire the width of the view, after which it is
//! spent a while and can be cut at close to.
use super::*;

/// Where it hangs in the air: its open mouth, from the view's left edge and up (tiles). The tip of its snout is TIP further left.
const HOVER: (f32, f32) = (9.7, 4.3);
pub const TIP: f32 = 2.4;
/// How fast she flies, and where in the view she can go (her feet).
const FLY_V: f32 = 7.4;
const AIR: (f32, f32, f32, f32) = (0.8, 6.6, 0.7, 7.5);
/// It bursts out; she is lifted; it comes at them out of the right; it begins.
const LIFT_AT: f32 = 1.15;
const BACK_AT: f32 = 2.3;
const BEGIN_AT: f32 = 3.7;
/// Its beam: how long it draws its breath (a line shows where), how long it burns, and how far above and below its mouth.
pub const BEAM_AT: f32 = 1.25;
pub const BEAM_S: f32 = 1.3;
pub const BEAM_H: f32 = 1.05;
/// Its flight across the view: when, from its start, it comes; the lane it comes through glows until then.
pub const DASH_AT: f32 = 1.7;
const DASH_V: f32 = 27.0;
/// How long it is spent, and how many cuts it takes meanwhile at most.
const SPENT: f32 = 3.0;
const CUTS: u8 = 4;

/// What it is doing in the air (Dragon's `act`).
pub const BONES: u8 = 11;
pub const FAN: u8 = 12;
pub const WAVE: u8 = 13;
pub const RINGS: u8 = 14;
pub const BEAM: u8 = 15;
pub const DASH: u8 = 16;
pub const SAGS: u8 = 17;
/// What comes at her (Shot's `k`): a small ball of fire, a great one that bursts into small ones, and a bone.
pub const SPARK: u8 = 6;
pub const BURSTER: u8 = 7;
pub const BONE: u8 = 9;

#[derive(Clone, Debug)]
pub struct Flight {
    /// How far the ground has dropped away, 0 to 1; how far they have flown (tiles: what goes by behind them goes by this).
    pub up: f32,
    pub way: f32,
    /// Its mouth (tiles, in the world), how fast that goes, and how its head is turned (degrees, up is more).
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub turn: f32,
    /// How far through a beat its wings are, 0 to 1.
    pub beat: f32,
    /// She is off the ground.
    pub off: bool,
    /// The lane it is about to fly through.
    pub lane: f32,
    /// What it did last of its fire; and where its head is in its swing.
    last: u8,
    swing: f32,
    /// Which of the things it can do it has done since it last had done them all (a bit for each): none twice before every one of them once.
    dealt: u32,
}

impl Game {
    /// She flies.
    pub fn airborne(&self) -> bool {
        self.fly.as_ref().is_some_and(|f| f.off)
    }

    /// In the air: where she is told to go, at once nearly, and no weight to her.
    pub(super) fn glide(&mut self, dt: f32, dir: f32) {
        let Some(f) = self.fly.as_ref() else { return };
        let (cam, lift) = (self.cam, self.lift);
        let ph = self.dragon.as_ref().map_or(0, |d| d.phase);
        let tip = f.x - TIP - 0.35;
        let act = self.dragon.as_ref().map_or(0, |d| d.act);
        let down = ph == 3 && self.dragon.as_ref().is_some_and(|d| d.t > 2.2);
        let clock = self.clock;
        let p = &mut self.p;
        p.dir = 1.0;
        p.on = false;
        p.ride = None;
        p.spin = 0.0;
        p.bubble = 0.0;
        p.buf = 0.0;
        p.low = 0.0;
        //  (going both ways at once is no faster than going one)
        let n = if dir != 0.0 && lift != 0.0 { 0.78 } else { 1.0 };
        let (mut wx, mut wy) = (dir * FLY_V * 0.85 * n, lift * FLY_V * n);
        if ph == 1 {
            //  (lifted off her feet, to the middle of the view)
            wx = ((cam + 3.2) - p.x) * 2.5;
            wy = (4.2 - p.y) * 3.2;
        } else if down {
            wx = 0.0;
            wy = ((2.0 - p.y) * 5.0).clamp(-6.0, 4.0);
        } else if dir == 0.0 && lift == 0.0 {
            //  (left alone she hangs there, rising and sinking a little)
            wy = 0.28 * (clock * 3.4).cos();
        }
        p.vx = approach(p.vx, wx, 62.0 * dt);
        p.vy = approach(p.vy, wy, 72.0 * dt);
        let most = if act == SAGS { tip } else { (cam + AIR.1).min(tip.max(cam + 4.0)) };
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        let (lo, hi) = (cam + AIR.0, most.max(cam + AIR.0));
        if p.x < lo || p.x > hi {
            //  (its head coming at her pushes her back, not all at once)
            p.x = if p.x > hi { (p.x - 12.0 * dt).max(hi) } else { lo };
            p.vx = 0.0;
        }
        let floor = if ph == 2 { AIR.2 } else { 0.0 };
        if p.y < floor || p.y > AIR.3 {
            p.y = p.y.clamp(floor, AIR.3);
            p.vy = 0.0;
        }
        p.prev_y = p.y;
        p.safe_x = p.x;
        p.safe_y = 2.0;
    }

    /// The dragon, all the while Akane fights it.
    pub(super) fn flight_step(&mut self, mut d: Dragon, ax: f32, dt: f32) {
        let mut cut = false;
        if let Some(f) = self.fly.as_mut() {
            f.way += dt * 15.0 * f.up;
            let hard = if d.act == DASH { 1.0 } else { (f.vy * 0.12).max(0.0) };
            f.beat = (f.beat + dt * (1.05 + hard)).fract();
        }
        match d.phase {
            0 => {
                if self.cam >= ax - 0.05 && self.p.x > ax + 3.0 {
                    d.phase = 1;
                    d.t = 0.0;
                    self.fly = Some(Flight { up: 0.0, way: 0.0, x: ax + 12.0, y: -7.0, vx: 0.0, vy: 0.0, turn: 0.0, beat: 0.0, off: false, lane: 0.0, last: 0, swing: 0.0, dealt: 0 });
                    self.emit(Ev::Rise);
                    self.snd(Snd::Roar);
                    self.shout("THE BONE DRAGON");
                }
            }
            1 => self.takes_wing(&mut d, ax, dt),
            2 => cut = self.flies_at_her(&mut d, ax, dt),
            3 => {
                //  hit once too often: it shakes, burning, and sinks; its head breaks up; and the ground comes back up under her
                d.mouth = (1.0 - d.t * 1.4).max(0.0);
                d.charge = 0.0;
                if let Some(f) = self.fly.as_mut() {
                    f.vy = approach(f.vy, if d.t < 1.5 { -0.7 } else { -9.0 }, 9.0 * dt);
                    f.vx = approach(f.vx, 0.0, 9.0 * dt);
                    f.x += f.vx * dt;
                    f.y += f.vy * dt;
                    f.turn = approach(f.turn, -10.0, 14.0 * dt);
                    f.up = 1.0 - ease((d.t - 2.2) / 1.3);
                }
                if d.t >= 1.5 && d.t - dt < 1.5 {
                    self.emit(Ev::Crumble);
                    self.snd(Snd::Crumble);
                }
                if d.t >= 3.9 {
                    d.phase = 4;
                    d.t = 0.0;
                    self.fly = None;
                    self.p.y = 2.0;
                    self.p.vy = 0.0;
                    self.p.vx = 0.0;
                    self.p.on = true;
                    self.dragon = Some(d);
                    return self.beaten();
                }
            }
            _ => {}
        }
        //  (her last heart gone, on easy: the arena has been made again, with a whole dragon in it, which is the one to keep)
        if self.dragon.is_some() {
            return;
        }
        self.dragon = Some(d);
        if cut {
            self.dragon_hit();
        }
    }

    /// It bursts up out of the ground and away over the top of the view; she is lifted after it; and it comes back, out of the right.
    fn takes_wing(&mut self, d: &mut Dragon, ax: f32, dt: f32) {
        let t = d.t;
        let now = |at: f32| t >= at && t - dt < at;
        let Some(f) = self.fly.as_mut() else { return };
        f.up = ease((t - LIFT_AT) / 1.3);
        if t < BACK_AT {
            f.x = ax + 12.0;
            f.y = -7.0 + 24.0 * ((t - 0.75) / 1.0).clamp(0.0, 1.6);
            f.turn = 34.0;
            f.vy = 18.0;
            d.mouth = 0.7;
        } else {
            let q = ease((t - BACK_AT) / 1.0);
            f.x = ax + 25.0 + (HOVER.0 - 25.0) * q;
            f.y = HOVER.1 + 1.6 * (1.0 - q);
            f.vy = 0.0;
            f.turn = -8.0 * (1.0 - q);
            d.mouth = ((t - 2.95) / 0.2).clamp(0.0, 1.0) * ((BEGIN_AT - 0.1 - t) / 0.25).clamp(0.0, 1.0);
        }
        if now(LIFT_AT) {
            f.off = true;
            self.p.vy = 7.0;
            self.p.on = false;
            self.emit(Ev::Flew);
            self.snd(Snd::Boing);
        }
        if now(0.75) || now(2.95) {
            self.emit(Ev::Rumble);
            self.snd(Snd::Roar);
        }
        if now(2.0) {
            self.shout("IT FLIES!  SO DO YOU");
        }
        if t >= BEGIN_AT {
            d.phase = 2;
            d.t = 0.0;
            d.act = 0;
            d.cool = 0.4;
            d.mouth = 0.0;
        }
    }

    /// Fighting: what it does, one thing after another. True when she has just cut it (spent, close to).
    fn flies_at_her(&mut self, d: &mut Dragon, ax: f32, dt: f32) -> bool {
        let Some(mut f) = self.fly.take() else { return false };
        let ph = d.worn() as usize;
        let quick = if self.lap > 1 { 0.85 } else { 1.0 };
        let (px, py) = (self.p.x, self.p.y + 0.75);
        f.up = 1.0;
        d.act_t += dt;
        let t = d.act_t;
        let now = |at: f32| t >= at && t - dt < at;
        let mut cut = false;
        //  (where it means to be, and how hard it goes there: in between, it drifts up and down, and after her a little)
        let mut to = (ax + HOVER.0 + 0.5 * (self.clock * 0.7).sin(), HOVER.1 + 1.1 * (self.clock * 1.15).sin() + (py - 4.6) * 0.22);
        let mut pull = 7.0;
        let mut done = false;
        let maw = (f.x - 0.5, f.y);
        match d.act {
            0 => {
                d.mouth = (d.mouth - dt * 4.0).max(0.0);
                d.charge = (d.charge - dt * 4.0).max(0.0);
                d.cool -= dt;
                if d.cool <= 0.0 {
                    self.what_next(d, &mut f, ph);
                }
            }
            BONES => {
                let gap = [0.62, 0.52, 0.44][ph - 1] * quick;
                let last = 0.45 + (d.n as f32 - 1.0) * gap;
                d.mouth = (t / 0.35).min(1.0) * ((last + 0.35 - t) / 0.3).clamp(0.0, 1.0);
                to.1 = to.1 * 0.5 + (py - 0.2) * 0.5;
                if d.fired < d.n && t >= 0.45 + d.fired as f32 * gap {
                    d.fired += 1;
                    self.bone_at(maw, (px, py), [6.6, 7.4, 8.2][ph - 1] / quick);
                }
                done = t >= last + 0.4;
            }
            FAN => {
                //  a fan of fire at her, and another, its gaps where the first one's fire was
                let gap = 0.62 * quick;
                let last = 0.6 + (d.n as f32 - 1.0) * gap;
                d.mouth = (t / 0.4).min(1.0) * ((last + 0.3 - t) / 0.3).clamp(0.0, 1.0);
                d.charge = (t / 0.55).min(1.0) * ((last + 0.05 - t) / 0.2).clamp(0.0, 1.0);
                if d.fired < d.n && t >= 0.6 + d.fired as f32 * gap {
                    let many = [5, 6, 7][ph - 1] + (d.fired % 2) as i32;
                    d.fired += 1;
                    let mid = (py - maw.1).atan2(px - maw.0);
                    for i in 0..many {
                        let a = mid + (i as f32 - (many - 1) as f32 / 2.0) * 0.23;
                        self.spark(maw, a, 5.2 + 0.3 * ph as f32);
                    }
                    self.snd(Snd::Fire);
                }
                done = t >= last + 0.35;
            }
            WAVE => {
                //  a stream of it, its head swinging: it comes as a wave, to be ridden; and now and then a bone among it
                let long = [2.4, 2.9, 3.3][ph - 1];
                d.mouth = (t / 0.4).min(1.0) * ((long + 0.8 - t) / 0.3).clamp(0.0, 1.0);
                d.charge = (t / 0.5).min(1.0) * ((long + 0.5 - t) / 0.2).clamp(0.0, 1.0);
                f.swing += dt * 2.5;
                to = (ax + HOVER.0 + 0.6, 4.3 + 2.3 * f.swing.sin());
                pull = 14.0;
                let every = 0.115;
                if t > 0.55 && t < 0.55 + long && (t / every).floor() != ((t - dt) / every).floor() {
                    d.fired = d.fired.wrapping_add(1);
                    if d.fired % [11, 9, 7][ph - 1] == 0 {
                        self.bone_at(maw, (px, py), 6.4);
                    } else {
                        self.spark(maw, std::f32::consts::PI, 6.4);
                    }
                    if d.fired % 3 == 1 {
                        self.snd(Snd::Squirt);
                    }
                }
                done = t >= long + 0.9;
            }
            RINGS => {
                //  great balls of fire, slow, that burst into rings of small ones
                let gap = 0.75 * quick;
                let last = 0.6 + (d.n as f32 - 1.0) * gap;
                d.mouth = (t / 0.4).min(1.0) * ((last + 0.3 - t) / 0.3).clamp(0.0, 1.0);
                d.charge = (t / 0.5).min(1.0) * ((last - t) / 0.2).clamp(0.0, 1.0);
                if d.fired < d.n && t >= 0.6 + d.fired as f32 * gap {
                    let high = d.fired % 2 == 0;
                    d.fired += 1;
                    let ty = if high { 7.2 } else { 2.0 };
                    let a = (ty - maw.1).atan2(-5.0);
                    self.shots.push(Shot { k: BURSTER, x: maw.0, y: maw.1, vx: 4.6 * a.cos(), vy: 4.6 * a.sin(), turn: 0.0, spin: 0.0, age: 0.0 });
                    self.snd(Snd::Fire);
                }
                done = t >= last + 0.9;
            }
            BEAM => {
                //  it draws its breath, following her; holds still, the way it will go lit; and lets go
                let hold = BEAM_AT - 0.45;
                if t < hold {
                    f.lane = (py + 0.1).clamp(1.7, 6.9);
                }
                to = (ax + HOVER.0 + 0.7, f.lane);
                pull = 18.0;
                d.charge = (t / (BEAM_AT * 0.8)).min(1.0) * ((BEAM_AT + BEAM_S - t) / 0.15).clamp(0.0, 1.0);
                d.mouth = (t / 0.6).min(1.0) * ((BEAM_AT + BEAM_S + 0.1 - t) / 0.3).clamp(0.0, 1.0);
                if now(BEAM_AT) {
                    self.emit(Ev::Rumble);
                    self.snd(Snd::Fire);
                    self.snd(Snd::Boom);
                }
                if t > BEAM_AT + 0.05 && t < BEAM_AT + BEAM_S && (py - f.y).abs() < BEAM_H + 0.15 {
                    self.fly = Some(f.clone());
                    self.burnt(px + 1.0);
                    if self.fly.is_none() || self.state != PLAY {
                        return false;
                    }
                }
                if t >= BEAM_AT + BEAM_S + 0.2 {
                    d.act = SAGS;
                    d.act_t = 0.0;
                    d.n = 0;
                    d.struck = false;
                    d.charge = 0.0;
                    if !d.told {
                        d.told = true;
                        self.shout("IT'S SPENT!  fly in and cut!");
                    }
                }
            }
            SAGS => {
                //  spent: it hangs there, its jaw slack, and she can get at it
                d.mouth = 0.3 + 0.05 * (t * 9.0).sin();
                to = (ax + 9.0, 3.6 + 0.3 * (t * 2.0).sin());
                pull = 3.0;
                let long = self.p.shark > 0.0;
                let near = f.x - TIP - self.p.x < if long { 4.2 } else { 2.0 } && (py - f.y - 0.5).abs() < 2.9;
                let swung = self.p.swing < SWING_HIT;
                if !swung {
                    d.struck = false;
                } else if near && !d.struck && d.n < CUTS {
                    d.struck = true;
                    d.n += 1;
                    self.p.swing_met = true;
                    cut = true;
                }
                //  (cut as often as it will stand, it shakes itself awake)
                done = t >= SPENT * quick || (d.n >= CUTS && t > 0.4);
            }
            _ => {
                //  across the view: it draws off to the right, a lane glows, and it comes through; and round again out of the right
                let gone = DASH_AT + 32.0 / DASH_V;
                pull = 0.0;
                if t < DASH_AT {
                    let q = ease(t / 0.9);
                    f.vx = 0.0;
                    f.x += ((ax + HOVER.0 + 14.0 * q) - f.x) * (1.0 - (-dt * 12.0).exp());
                    f.y += (f.lane - f.y) * (1.0 - (-dt * 4.0).exp());
                    d.mouth = 0.0;
                } else if t < gone {
                    f.x -= DASH_V * dt;
                    f.y = f.lane;
                    f.vx = -DASH_V;
                    d.mouth = 0.75;
                    //  (its head is what hurts: its wings and its bones behind go by over and under her)
                    if px > f.x - TIP && px < f.x + 4.6 && py > f.y - 1.35 && py < f.y + 2.5 {
                        self.fly = Some(f.clone());
                        self.burnt(px + 1.0);
                        if self.fly.is_none() || self.state != PLAY {
                            return false;
                        }
                    }
                } else {
                    if t - dt < gone {
                        f.x = ax + 24.0;
                        f.y = HOVER.1 + 1.0;
                    }
                    d.mouth = 0.0;
                    f.vx = 0.0;
                    f.x += ((ax + HOVER.0) - f.x) * (1.0 - (-dt * 3.6).exp());
                    done = f.x < ax + HOVER.0 + 0.8;
                }
                if now(DASH_AT) {
                    self.emit(Ev::Rumble);
                    self.snd(Snd::Roar);
                }
            }
        }
        if done {
            d.last = d.act;
            d.act = 0;
            d.act_t = 0.0;
            d.charge = 0.0;
            d.cool = ([0.55, 0.42, 0.3][ph - 1] + 0.2 * self.rng.f()) * quick;
        }
        if pull > 0.0 {
            to.1 = to.1.clamp(1.7, 6.9);
            let k = 1.0 - (-dt * pull * 0.6).exp();
            let was = (f.x, f.y);
            f.x += (to.0 - f.x) * k;
            f.y += (to.1 - f.y) * k;
            f.vx = (f.x - was.0) / dt.max(1e-4);
            f.vy = (f.y - was.1) / dt.max(1e-4);
        }
        let turn = match d.act {
            SAGS => -9.0,
            DASH if t >= DASH_AT => 0.0,
            BEAM => 0.0,
            _ => (f.vy * 1.6).clamp(-11.0, 11.0),
        };
        f.turn = approach(f.turn, turn, 60.0 * dt);
        self.fly = Some(f);
        cut
    }

    /// What it does next: bones, whenever the last thing was not; else fire, never the same twice together, and more kinds of it the more it is
    /// hurt.
    fn what_next(&mut self, d: &mut Dragon, f: &mut Flight, ph: usize) {
        d.act_t = 0.0;
        d.fired = 0;
        d.since = d.since.saturating_add(1);
        if d.last != BONES {
            d.act = BONES;
            d.n = [2, 3, 3][ph - 1] + (self.rng.f() < 0.5) as u8;
            return;
        }
        let kinds: &[u8] = match ph {
            1 => &[FAN, WAVE],
            _ => &[FAN, WAVE, RINGS, DASH, BEAM],
        };
        if kinds.iter().all(|k| f.dealt & 1 << k != 0) {
            f.dealt = 0;
        }
        let left: Vec<u8> = kinds.iter().copied().filter(|k| f.dealt & 1 << k == 0 && *k != f.last).collect();
        let k = if left.is_empty() { kinds[0] } else { left[self.rng.i(0, left.len() as i32 - 1) as usize] };
        f.dealt |= 1 << k;
        f.last = k;
        d.act = k;
        match k {
            FAN => d.n = [2, 3, 3][ph - 1],
            RINGS => d.n = [2, 2, 3][ph - 1],
            DASH => {
                //  (the half of the view she is in, so she has to go to the other)
                f.lane = if self.p.y + 0.75 > 4.7 { 6.1 } else { 2.3 };
                self.shout("LOOK OUT!");
            }
            BEAM => self.snd(Snd::Roar),
            WAVE => f.swing = if self.rng.f() < 0.5 { 0.0 } else { std::f32::consts::PI },
            _ => {}
        }
    }

    /// A bone from its mouth, straight at where she is, turning.
    fn bone_at(&mut self, (x, y): (f32, f32), (px, py): (f32, f32), v: f32) {
        let ty = py + (self.rng.f() - 0.5) * 0.9;
        let n = (px - x).hypot(ty - y).max(0.1);
        let turn = self.rng.f() * 180.0;
        self.shots.push(Shot { k: BONE, x, y, vx: (px - x) / n * v, vy: (ty - y) / n * v, turn, spin: -620.0, age: 0.0 });
        self.snd(Snd::Spit);
    }
    fn spark(&mut self, (x, y): (f32, f32), a: f32, v: f32) {
        self.shots.push(Shot { k: SPARK, x, y, vx: v * a.cos(), vy: v * a.sin(), turn: 0.0, spin: 0.0, age: 0.0 });
    }

    /// Something of the dragon's has hurt her, in the air: as anywhere, but she is only knocked a little.
    fn burnt(&mut self, from: f32) {
        if self.p.inv > 0.0 || self.p.star > 0.0 {
            return;
        }
        if self.hit(from) && self.fly.is_some() {
            self.p.vx = -4.0;
            self.p.vy *= 0.2;
        }
    }

    /// What is in the air between them. Fire goes straight on and hurts (only the middle of her: her hair, her horns and her feet do not
    /// count); a bone in front of her as she swings goes back into its mouth.
    pub(super) fn flight_shots(&mut self, dt: f32) {
        let (_, ph) = self.size();
        let (px, py) = (self.p.x, self.p.y);
        let mid = py + 0.5 * ph + 0.12;
        let swinging = self.p.swing < SWING_HIT;
        let far = if self.p.shark > 0.0 { SLASH_BONE.1 } else { SLASH_BONE.0 + 0.2 };
        let Some((tx, ty)) = self.maw() else { return };
        let cam = self.cam;
        let live = self.dragon.as_ref().is_some_and(|d| d.phase == 2);
        let (mut cracks, mut home, mut hurt, mut burst) = (vec![], 0, None, vec![]);
        let mut met = false;
        self.shots.retain_mut(|s| {
            s.age += dt;
            s.turn = (s.turn + s.spin * dt).rem_euclid(360.0);
            if s.k == 4 {
                let (dx, dy) = (tx - s.x, ty - s.y);
                let n = dx.hypot(dy).max(0.001);
                let step = 19.0 * dt;
                if n <= step + 0.25 {
                    home += 1;
                    return false;
                }
                s.x += dx / n * step;
                s.y += dy / n * step;
                return true;
            }
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            if !live || s.x < cam - 1.0 || s.x > cam + 21.0 || s.y < -1.2 || s.y > 11.2 {
                return false;
            }
            if s.k == BURSTER && (s.age > 1.15 || s.x < cam + 4.6) {
                burst.push((s.x, s.y));
                return false;
            }
            if s.k == BONE {
                let reach = s.x - px;
                if swinging && reach > -0.6 && reach < far && s.y > py - 0.9 && s.y < py + ph + 1.3 {
                    s.k = 4;
                    s.spin = 1400.0;
                    met = true;
                    cracks.push((s.x, s.y));
                    return true;
                }
            }
            let (w, h) = match s.k {
                BONE => (0.5, 0.72),
                BURSTER => (0.46, 0.62),
                _ => (0.29, 0.42),
            };
            if (s.x - px).abs() < w && (s.y - mid).abs() < h {
                hurt = Some(s.x + 1.0);
                if s.k == BONE {
                    cracks.push((s.x, s.y));
                }
                return false;
            }
            true
        });
        self.p.swing_met |= met;
        for (x, y) in burst {
            let from = self.rng.f() * 0.6;
            let n = if self.dragon.as_ref().is_some_and(|d| d.worn() == 3) { 10 } else { 8 };
            for i in 0..n {
                self.spark((x, y), from + i as f32 * std::f32::consts::TAU / n as f32, 3.9);
            }
            self.snd(Snd::Pop);
        }
        for (x, y) in cracks {
            (self.hx, self.hy) = (x, y);
            self.emit(Ev::Crack);
            self.snd(Snd::Crack);
        }
        for _ in 0..home {
            self.dragon_hit();
        }
        if let Some(from) = hurt {
            self.burnt(from);
        }
    }

    /// The demo's hands in the air: of the ways she could go, the one that keeps her clearest of what is coming, near where she likes to be; and a
    /// swing at a bone that has come close enough.
    pub(super) fn demo_flies(&mut self) -> (f32, bool) {
        let (px, py, cam) = (self.p.x, self.p.y, self.cam);
        let (Some(f), Some(d)) = (self.fly.as_ref(), self.dragon.as_ref()) else { return (0.0, false) };
        if d.phase != 2 {
            return (0.0, false);
        }
        let mid = |y: f32| y + 0.75;
        let mut want = (cam + 2.6, 3.6);
        if d.act == SAGS {
            want = (f.x - TIP - 1.2, f.y - 0.4);
        } else if let Some(b) = self.shots.iter().filter(|s| s.k == BONE && s.x > px).min_by(|a, b| a.x.total_cmp(&b.x)) {
            want.1 = b.y + b.vy / b.vx.min(-0.1) * (px + 1.0 - b.x) - 0.75;
        }
        let (mut best, mut way) = (f32::MAX, (0.0, 0.0));
        for dx in [-1.0, 0.0, 1.0f32] {
            for dy in [-1.0, 0.0, 1.0f32] {
                let n = if dx != 0.0 && dy != 0.0 { 0.78 } else { 1.0 };
                let mut bad = 0.0;
                for step in 1..=9 {
                    let t = step as f32 * 0.07;
                    let go = t.min(0.3);
                    let x = (px + dx * n * FLY_V * 0.85 * go).clamp(cam + AIR.0, cam + 12.0);
                    let y = mid((py + dy * n * FLY_V * go).clamp(AIR.2, AIR.3));
                    for s in self.shots.iter().filter(|s| s.k != 4) {
                        let (sx, sy) = (s.x + s.vx * t - x, s.y + s.vy * t - y);
                        let (w, h) = if s.k == BONE { (0.6, 0.8) } else { (0.62, 0.78) };
                        //  (a bone ahead of her she means to hit)
                        if sx.abs() < w && sy.abs() < h && !(s.k == BONE && self.p.swing_cd <= 0.0) {
                            bad += 6.0 / step as f32 + 4.0;
                        }
                    }
                    if d.act == BEAM && (y - f.lane).abs() < BEAM_H + 0.5 {
                        bad += 5.0;
                    }
                    if d.act == DASH && y > f.lane - 1.7 && y < f.lane + 2.9 {
                        bad += 5.0;
                    }
                }
                let (ex, ey) = (px + dx * 0.4, py + dy * 0.4);
                bad += 0.5 * (ex - want.0).abs() + 0.9 * (ey - want.1).abs();
                if bad < best {
                    (best, way) = (bad, (dx, dy));
                }
            }
        }
        let close = self.shots.iter().any(|s| s.k == BONE && s.x - px > -0.3 && s.x - px < 1.9 && s.y > py - 0.7 && s.y < py + 2.3);
        let at_it = d.act == SAGS && f.x - TIP - px < 1.8 && (mid(py) - f.y - 0.5).abs() < 2.6;
        self.lift = way.1;
        if close || at_it {
            self.swing();
        }
        (way.0, false)
    }
}

/// 0 to 1 and no further, slow at each end.
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
