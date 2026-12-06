//! What moves by itself: springs, and particles (worked out from the time, none of them stored).

use crate::canvas::{mix, Canvas, Col};

#[derive(Clone, Copy)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
    pub target: f32,
    k: f32,
    d: f32,
}

impl Spring {
    pub const fn new(x: f32, k: f32, d: f32) -> Spring {
        Spring { x, v: 0.0, target: x, k, d }
    }
    pub const fn lively(x: f32) -> Spring {
        Spring::new(x, 170.0, 19.0)
    }
    pub const fn calm(x: f32) -> Spring {
        Spring::new(x, 150.0, 23.0)
    }
    pub const fn quick(x: f32) -> Spring {
        Spring::new(x, 420.0, 40.0)
    }
    /// The one that gets there in that time without overshooting.
    pub fn over(x: f32, seconds: f32) -> Spring {
        let w = 6.64 / seconds.max(0.016);
        Spring::new(x, w * w, 2.0 * w)
    }
    /// There at once, and from there on to `target`.
    pub fn jump(&mut self, x: f32, target: f32) {
        self.x = x;
        self.v = 0.0;
        self.target = target;
    }
    pub fn impulse(&mut self, v: f32) {
        self.v += v;
    }
    pub fn step(&mut self, dt: f32) {
        if self.v == 0.0 && self.x == self.target {
            return;
        }
        if (self.x - self.target).abs() < 1e-4 && self.v.abs() < 1e-3 {
            self.x = self.target;
            self.v = 0.0;
            return;
        }
        let steps = (dt / 0.002).ceil().max(1.0);
        let h = dt / steps;
        for _ in 0..steps as u32 {
            let a = -self.k * (self.x - self.target) - self.d * self.v;
            self.v += a * h;
            self.x += self.v * h;
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Shape {
    Dot,
    Square,
    /// A streak along where it is going: sparks, rain.
    Spark,
}

#[derive(Clone, Copy)]
pub struct Particles {
    pub at: (f32, f32),
    /// They are born in a box this size, about `at`.
    pub area: (f32, f32),
    pub count: u32,
    pub life: (f32, f32),
    pub speed: (f32, f32),
    /// Where they go and how open the fan is, in degrees (-90 is up).
    pub direction: f32,
    pub spread: f32,
    pub gravity: (f32, f32),
    pub drag: f32,
    /// At birth and at death.
    pub size: (f32, f32),
    pub colors: (Col, Col),
    pub opacity: (f32, f32),
    pub shape: Shape,
    /// A soft light round each.
    pub glow: bool,
}

impl Default for Particles {
    fn default() -> Self {
        Particles {
            at: (0.0, 0.0), area: (0.0, 0.0), count: 100, life: (1.0, 1.0), speed: (60.0, 60.0), direction: -90.0, spread: 360.0, gravity: (0.0, 0.0),
            drag: 0.0, size: (4.0, 4.0), colors: (crate::canvas::WHITE, crate::canvas::WHITE), opacity: (1.0, 0.0), shape: Shape::Dot, glow: false,
        }
    }
}

fn pcg(v: u32) -> u32 {
    let s = v.wrapping_mul(747796405).wrapping_add(2891336453);
    let w = ((s >> ((s >> 28) + 4)) ^ s).wrapping_mul(277803737);
    (w >> 22) ^ w
}
/// A number from 0 to 1, always the same for the same three.
fn chance(a: u32, b: u32, k: u32) -> f32 {
    pcg(a ^ pcg(b ^ pcg(k))) as f32 / 4294967295.0
}

/// What an emitter remembers: when it was switched on and off, and where it is going.
#[derive(Clone, Copy)]
pub struct Emitter {
    on: bool,
    start: f32,
    stop: f32,
    at: (f32, f32),
    velocity: (f32, f32),
    seen: f32,
    seed: u32,
}

impl Emitter {
    pub fn new(seed: u32) -> Emitter {
        Emitter { on: false, start: f32::MIN, stop: f32::MIN, at: (0.0, 0.0), velocity: (0.0, 0.0), seen: f32::MIN, seed }
    }

    /// Draws its particles as they are at `now`. `emitting`: they keep being born; `burst`: or all at once, when that last happened (below 0:
    /// never).
    pub fn draw(&mut self, c: &mut Canvas, p: &Particles, now: f32, emitting: bool, burst: Option<f32>) {
        if self.seen == f32::MIN {
            self.at = p.at;
            self.seen = now;
        }
        // where the emitter is going, softened: what it leaves behind is born where it was, not where it is now
        let dt = now - self.seen;
        if dt > 1e-4 {
            let v = ((p.at.0 - self.at.0) / dt, (p.at.1 - self.at.1) / dt);
            let k = (dt / 0.08).min(1.0);
            self.velocity = (self.velocity.0 + (v.0 - self.velocity.0) * k, self.velocity.1 + (v.1 - self.velocity.1) * k);
            self.at = p.at;
            self.seen = now;
        }
        if emitting && !self.on {
            self.on = true;
            self.start = now;
        } else if !emitting && self.on {
            self.on = false;
            self.stop = now;
        }
        let life = (p.life.0.max(0.01), p.life.1.max(0.01));
        let most = life.0.max(life.1);
        let bt = burst.unwrap_or(-1.0);
        let alive = self.on || now - self.stop < most || (bt >= 0.0 && now - bt < most + 0.1);
        if !alive {
            return;
        }
        let start = if self.start == f32::MIN { 1e9 } else { self.start };
        let stop = if self.on { 1e9 } else { self.stop };
        let (dir, spread) = (p.direction.to_radians(), p.spread.to_radians());
        for i in 0..p.count {
            // when it was born, and in which round (each round, another particle)
            let (born, round);
            if burst.is_some() {
                if bt < 0.0 {
                    return;
                }
                born = bt + chance(self.seed, i, 7) * 0.06;
                round = (bt.max(0.0) * 1000.0) as u32;
            } else {
                // a steady stream: each is born once per `most`, spread evenly
                let phase = i as f32 / p.count as f32 * most;
                let since = now - start - phase;
                if since < 0.0 {
                    continue;
                }
                let mut n = (since / most).floor();
                let mut b = start + phase + n * most;
                // switched off: the ones born after it are not there; the last ones finish
                if b > stop {
                    n -= 1.0;
                    b -= most;
                    if n < 0.0 {
                        continue;
                    }
                }
                born = b;
                round = n as u32;
            }
            let r = round.wrapping_mul(11);
            let l = life.0 + (life.1 - life.0) * chance(self.seed, i, r.wrapping_add(1));
            let age = now - born;
            if age < 0.0 || age > l {
                continue;
            }
            let t = age / l;
            let bx = ((chance(self.seed, i, r.wrapping_add(2)) - 0.5) * p.area.0, (chance(self.seed, i, r.wrapping_add(3)) - 0.5) * p.area.1);
            let st = (p.at.0 + bx.0 - self.velocity.0 * age, p.at.1 + bx.1 - self.velocity.1 * age);
            let angle = dir + (chance(self.seed, i, r.wrapping_add(4)) - 0.5) * spread;
            let speed = p.speed.0 + (p.speed.1 - p.speed.0) * chance(self.seed, i, r.wrapping_add(5));
            let v0 = (angle.cos() * speed, angle.sin() * speed);
            let g = p.gravity;
            let (at, vel);
            if p.drag > 0.001 {
                let slow = (-p.drag * age).exp();
                let f = (1.0 - slow) / p.drag;
                at = (st.0 + v0.0 * f + g.0 * (age - f) / p.drag, st.1 + v0.1 * f + g.1 * (age - f) / p.drag);
                vel = (v0.0 * slow + g.0 * (1.0 - slow) / p.drag, v0.1 * slow + g.1 * (1.0 - slow) / p.drag);
            } else {
                at = (st.0 + v0.0 * age + 0.5 * g.0 * age * age, st.1 + v0.1 * age + 0.5 * g.1 * age * age);
                vel = (v0.0 + g.0 * age, v0.1 + g.1 * age);
            }
            let size = p.size.0 + (p.size.1 - p.size.0) * t;
            let alpha = p.opacity.0 + (p.opacity.1 - p.opacity.0) * t;
            if size <= 0.01 || alpha <= 0.001 {
                continue;
            }
            let col = mix(p.colors.0, p.colors.1, t).o(alpha);
            match p.shape {
                Shape::Dot => {
                    if p.glow {
                        c.ellipse(at.0, at.1, size * 0.5 + 3.0, col.o(0.22));
                    }
                    c.ellipse(at.0, at.1, size * 0.5, col)
                }
                Shape::Square => c.rectc(at.0, at.1, size, size, 0.0, col),
                Shape::Spark => {
                    let fast = vel.0.hypot(vel.1);
                    let along = if fast > 0.001 { (vel.0 / fast, vel.1 / fast) } else { (1.0, 0.0) };
                    let (ex, ey) = (size * 0.5 + fast * 0.03, (size * 0.22).max(0.6));
                    let h = (ex - ey).max(0.0);
                    if p.glow {
                        c.line(at.0 - along.0 * h, at.1 - along.1 * h, at.0 + along.0 * h, at.1 + along.1 * h, 2.0 * ey + 6.0, col.o(0.2));
                    }
                    c.line(at.0 - along.0 * h, at.1 - along.1 * h, at.0 + along.0 * h, at.1 + along.1 * h, 2.0 * ey, col);
                }
            }
        }
    }
}
