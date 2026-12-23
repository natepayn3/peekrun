//! Akane's fight in the air, drawn: the sky going by, the ground dropping away and coming back, the Bone Dragon on the wing (assets/flyer.py),
//! what it shoots, and the red air that holds her up.
use super::*;
use crate::game::flight::{Flight, BEAM, BEAM_AT, BEAM_H, BEAM_S, BURSTER, DASH, DASH_AT, SAGS, SPARK};
use crate::game::Dragon;

/// The dragon's numbers, in the space its skull and jaw share: the hinge, the top of the jaw, its eye, its mouth, its nostril; and from the
/// skull's corner to its shoulder, where the body and the wings hang.
const HINGE: [f32; 2] = at::F_AT[0];
const JAW_Y: f32 = at::F_AT[1][1];
const EYE: [f32; 2] = at::F_AT[2];
const MAW: [f32; 2] = at::F_AT[3];
const NOSE: [f32; 2] = at::F_AT[4];
const SHOULDER: (f32, f32) = (262.0, 34.0);

/// How far down the ground is drawn, in the view's pixels, while they are up.
pub fn sunk(g: &Game) -> f32 {
    g.fly.as_ref().map_or(0.0, |f| (f.up * 150.0).round())
}

/// What the far-off is drawn by: it goes by as they fly, and sinks under them, the nearer the more.
pub fn sky_k(g: &Game, k: &K) -> K {
    let Some(f) = &g.fly else { return *k };
    K { cam: k.cam + f.way, sink: f.up * 190.0, ..*k }
}

/// Over the sky and under them: clouds going by below, lit red from over them, quicker the nearer; and streaks of air.
pub fn clouds(c: &mut Canvas, g: &Game, k: &K, near: bool) {
    let Some(f) = g.fly.as_ref().filter(|f| f.up > 0.01) else { return };
    let (vw, vh) = VIEW;
    let px = f.way * TILE_PX;
    //  (each layer: how quick, how low, how big a step between clouds, its colour, how solid)
    let layers: &[(f32, f32, f32, [f32; 3], f32)] = if near { &[(1.7, 12.0, 74.0, [0.36, 0.14, 0.2], 0.92)] } else { &[(0.55, 74.0, 58.0, [0.62, 0.3, 0.34], 0.7), (1.0, 48.0, 64.0, [0.5, 0.2, 0.26], 0.9)] };
    for (n, (quick, high, step, tint, solid)) in layers.iter().enumerate() {
        let count = (vw / step).ceil() as i32 + 4;
        let wide = count as f32 * step;
        for i in 0..count {
            let fi = i as f32 + 37.0 * n as f32 + if near { 90.0 } else { 0.0 };
            let r = at::CLOUD[i as usize % 2];
            let x = md(i as f32 * step + 22.0 * rnd(fi + 3.0) - px * quick, wide) - 110.0;
            let y = vh - high * f.up + 14.0 * rnd(fi + 9.0) + (1.0 - f.up) * 40.0;
            put(c, k, x.round(), y.round(), r, i % 3 == 0, *solid * f.up, *tint);
        }
        //  (and under them, no more seen of what is below)
        let (sx, sy) = scr(k, 0.0, vh - high * f.up + 40.0);
        let dot = k.cs / TILE_PX;
        c.rect(sx, sy, vw * dot, (high + 10.0) * dot, 0.0, rgb(0.72 * tint[0], 0.6 * tint[1], 0.62 * tint[2]).o(0.85 * f.up));
    }
    if !near {
        for i in 0..14 {
            let fi = i as f32;
            let quick = 1.6 + 1.6 * rnd(fi + 40.0);
            let len = (18.0 + 50.0 * rnd(fi + 41.0)).round();
            let x = md(fi * 97.0 - px * quick, vw + 240.0) - 120.0;
            let y = (20.0 + 300.0 * rnd(fi + 42.0 + (px * quick / (vw + 240.0) + fi * 0.13).floor() * 0.0)).round();
            let (sx, sy) = scr(k, x.round(), y);
            c.rect(sx, sy, len * k.cs / TILE_PX, k.cs / TILE_PX, 0.0, hex(0xffb8a8).o(0.22 * f.up));
        }
    }
}

/// The red air under her that holds her up: a glow, and sparks that stream back off her feet.
pub fn aura(c: &mut Canvas, g: &Game, k: &K) {
    if !g.airborne() || g.state == OVER {
        return;
    }
    let (x, y) = (vx(k, g.p.x), vy(g.p.y));
    let beat = 0.85 + 0.15 * sd(k.time * 420.0);
    light(c, k, x - 6.0, y - 22.0, 1, 0xff2a48, 0.5 * beat);
    light(c, k, x - 10.0, y - 6.0, 0, 0xff6a5a, 0.75 * beat);
    for i in 0..13 {
        let fi = i as f32;
        let ph = fract(k.time * (1.5 + 0.5 * rnd(fi + 5.0)) + fi * 0.137);
        let from = (x - 8.0 - 8.0 * rnd(fi), y - 4.0 - 8.0 * rnd(fi + 20.0));
        let (sx, sy) = (from.0 - 74.0 * ph, from.1 - g.p.vy * 5.0 * -ph + 5.0 * sd(k.time * 300.0 + fi * 70.0) * ph);
        speck(c, k, sx, sy, if ph < 0.35 { 3.0 } else if ph < 0.7 { 2.0 } else { 1.0 }, mix(hex(0xffd0b8), hex(0xe0203a), (ph * 1.8).min(1.0)).o(0.95 * (1.0 - ph)));
    }
}

/// A point at (px, py) from (cx, cy), turned `deg` about it.
fn about((cx, cy): (f32, f32), (x, y): (f32, f32), deg: f32) -> (f32, f32) {
    let (s, co) = deg.to_radians().sin_cos();
    (cx + co * (x - cx) - s * (y - cy), cy + s * (x - cx) + co * (y - cy))
}

/// The dragon, on the wing. From the back: its far wing, its tail, the fire in its ribs and the ribs over it, its neck, its near wing, its
/// jaw and its skull. The wings beat, and its body rises as they come down; its head goes first and the rest of it follows.
pub fn dragon(c: &mut Canvas, k: &K, f: &Flight, d: &Dragon) {
    let time = k.time;
    let dying = d.phase == 3;
    let broke = dying && d.t >= BREAK_AT;
    let dash = d.act == DASH && d.act_t >= DASH_AT && f.vx < -1.0;
    let spent = d.phase == 2 && d.act == SAGS;
    let knock = if d.phase == 2 { (1.0 - d.hurt / 0.3).clamp(0.0, 1.0).powi(2) } else { 0.0 };
    let shake = if dying && !broke { 1.0 + 3.0 * d.t / BREAK_AT } else if d.phase == 2 && d.act == BEAM && d.act_t > BEAM_AT { 1.5 } else { 0.0 };
    let (jx, jy) = ((sd(time * 2900.0) * shake).round(), (sd(time * 2300.0 + 40.0) * shake * 0.6).round());
    let flash = if d.phase == 2 {
        (1.0 - d.hurt / 0.16).clamp(0.0, 1.0)
    } else if dying && !broke && fract(d.t * (7.0 + 9.0 * d.t)) < 0.4 {
        0.75
    } else {
        0.0
    };
    let anger = if dying { 2 } else { d.worn() as usize - 1 };
    let plain = [1.0; 3];
    //  the corner of its skull's picture, from its mouth; its body, a little behind where that is going
    let bob = -5.0 * cd(f.beat * 360.0 + 50.0);
    let (x0, y0) = (vx(k, f.x) - MAW[0] + jx + (8.0 * knock).round(), vy(f.y) - MAW[1] + jy + (bob * 0.4).round());
    let (lagx, lagy) = ((-f.vx * 0.5).clamp(-10.0, 14.0), (f.vy * 2.6).clamp(-26.0, 26.0));
    let fall = if broke { (d.t - BREAK_AT).powi(2) * 230.0 } else { 0.0 };
    let (bx, by) = ((x0 + SHOULDER.0 + lagx).round(), (y0 + SHOULDER.1 + lagy + bob + fall).round());
    if x0 > VIEW.0 + 330.0 || bx < -330.0 {
        return;
    }
    let dim = if dying { 1.0 - 0.25 * (d.t / 3.0).min(1.0) } else { 1.0 };
    let tint = [dim; 3];
    //  its wings: through the beat; held back as it goes across the view; hanging when it is spent
    let n = if dash { 4 + (fract(time * 6.0) * 2.0) as usize } else if spent || dying { 5 } else { (f.beat * 8.0) as usize % 8 };
    let wing = |c: &mut Canvas, dx: f32, dy: f32, tint: [f32; 3]| {
        let (r, a) = (at::F_WING[n], at::F_WING_AT[n]);
        put(c, k, bx + dx - a[0], by + dy - a[1], r, false, 1.0, tint);
    };
    wing(c, 20.0, -12.0, [0.5 * dim, 0.42 * dim, 0.5 * dim]);
    //  its tail: one bone after another, along a curve that runs down it as it flies
    let hip = (bx + 166.0, by + 40.0);
    let (mut tx, mut ty, mut a) = (hip.0, hip.1, 8.0f32);
    for i in 0..13 {
        let fi = i as f32;
        let r = at::F_NECK[(1 + i / 3).min(5)];
        let step = [15.0, 13.0, 11.0, 9.0, 8.0][(i / 3).min(4)];
        a += 7.0 * sd(time * 210.0 - fi * 38.0) + 1.5;
        putt(c, k, tx.round(), ty.round(), a, r, 1.0, tint);
        (tx, ty) = (tx + step * cd(a), ty + step * sd(a));
    }
    {
        let r = at::F_STING[0];
        let (sx, sy) = scr(k, tx, ty);
        c.push_turn(sx, sy, a);
        put(c, k, tx - 8.0, ty - 24.0, r, false, 1.0, tint);
        c.pop();
    }
    //  the fire in its ribs (higher the more it is hurt), and the bones of it over that
    if !broke {
        let r = looped(&at::D_FLAME, time, 11.0);
        light(c, k, bx + 48.0, by + 44.0, 1, FIRE[2], 0.45 + 0.2 * anger as f32);
        putc(c, k, bx + 44.0, by + 50.0, r, false, 1.0, plain);
        if anger >= 1 {
            putc(c, k, bx + 68.0, by + 44.0, looped(&at::D_FLAME, time + 0.37, 12.0), true, 1.0, plain);
        }
        if anger >= 2 {
            putc(c, k, bx + 22.0, by + 54.0, looped(&at::D_FLAME_S, time + 0.2, 13.0), false, 1.0, plain);
        }
    }
    let ba = at::F_BODY_AT[0];
    put(c, k, bx - ba[0], by - ba[1], at::F_BODY[0], false, 1.0, tint);
    if flash > 0.0 {
        put(c, k, bx - ba[0], by - ba[1], at::F_BODY[1], false, flash, plain);
    }
    let hinge = (x0 + HINGE[0], y0 + HINGE[1]);
    if broke {
        return wreck(c, k, d, (x0, y0), tint, |c| wing(c, 0.0, 0.0, tint));
    }
    //  (its whole head turns about where its neck is: nose up is more)
    let open = if dying { (d.t / 0.3).min(1.0) * (0.92 + 0.08 * sd(time * 2100.0)) } else { d.mouth };
    let tilt = f.turn + 5.0 * knock;
    let (up, down) = (tilt + 17.0 * open, tilt - 6.0 * open);
    //  its neck: from the back of its skull over to its shoulder
    let (na, nb) = (about(hinge, (hinge.0 - 24.0, hinge.1 - 46.0), tilt), (bx - 34.0, by - 6.0));
    let top = ((na.0 + nb.0) / 2.0, na.1.min(nb.1) - 20.0);
    for i in (0..6).rev() {
        let t = i as f32 / 5.0;
        let q = |t: f32| {
            let u = 1.0 - t;
            (u * u * na.0 + 2.0 * u * t * top.0 + t * t * nb.0, u * u * na.1 + 2.0 * u * t * top.1 + t * t * nb.1)
        };
        let (p, p2) = (q(t), q(t + 0.05));
        putt(c, k, p.0.round(), p.1.round(), (p2.1 - p.1).atan2(p2.0 - p.0).to_degrees(), at::F_NECK[1], 1.0, tint);
    }
    wing(c, 0.0, 0.0, tint);
    //  what gathers in its mouth before it lets go of it (behind its teeth)
    let (a, b) = (about(hinge, (x0 + MAW[0], y0 + MAW[1]), up), about(hinge, (x0 + MAW[0], y0 + MAW[1] + 5.0), down));
    let maw = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    if d.charge > 0.0 {
        let f = d.charge * (0.85 + 0.15 * sd(time * 2200.0));
        light(c, k, maw.0, maw.1, 2, FIRE[2], 0.5 * f);
        let r = if d.charge < 0.6 { looped(&at::D_ORB_S, time, 14.0) } else { looped(&at::D_ORB, time, 14.0) };
        putc(c, k, maw.0, maw.1, r, false, 1.0, plain);
        for i in 0..8 {
            let ph = fract(time * 2.2 + i as f32 * 0.37);
            let a = i as f32 * 47.0 + 20.0;
            let far = 44.0 * (1.0 - ph);
            speck(c, k, maw.0 + cd(a) * far, maw.1 + sd(a) * far * 0.7, if ph > 0.6 { 2.0 } else { 1.0 }, hex(FIRE[4]).o(d.charge * ph));
        }
    }
    //  its jaw, and its skull over it, the fire showing through that once it is angry
    let (hx, hy) = scr(k, hinge.0, hinge.1);
    for (deg, y, r) in [(down, JAW_Y, &at::F_JAW), (up, 0.0, &at::F_SKULL)] {
        c.push_turn(hx, hy, deg);
        put(c, k, x0, y0 + y, r[0], false, 1.0, tint);
        if y == 0.0 && anger >= 1 {
            let (h, a) = (at::F_HOT[anger - 1], at::F_HOT_AT[anger - 1]);
            put(c, k, x0 + a[0], y0 + a[1], h, false, 0.72 + 0.28 * sd(time * 330.0), plain);
        }
        if flash > 0.0 {
            put(c, k, x0, y0 + y, r[1], false, flash, plain);
        }
        c.pop();
    }
    //  its eye: a coal with a slit, its fire blown back as it flies
    let (ex, ey) = about(hinge, (x0 + EYE[0], y0 + EYE[1]), up);
    let low = if spent { 0.35 } else if dying { 1.0 - (d.t / BREAK_AT).min(1.0) * 0.7 } else { 1.0 };
    light(c, k, ex, ey, 1, FIRE[2], 0.5 * low);
    if low > 0.5 || fract(time * 9.0) < 0.5 {
        let a = at::D_EYE_AT[0];
        put(c, k, (ex - a[0]).round(), (ey - a[1] + 3.0).round(), looped(&at::D_EYE, time, 11.0), false, 1.0, plain);
    }
    for i in 0..(4 + 4 * anger) {
        let ph = fract(time * (0.8 + 0.09 * i as f32) + i as f32 * 0.37);
        speck(c, k, ex + 6.0 + ph * (64.0 + 7.0 * i as f32), ey - 8.0 - ph * (12.0 + 4.0 * i as f32) + 3.0 * sd(time * 300.0 + i as f32 * 80.0), if ph < 0.4 { 2.0 } else { 1.0 }, mix(hex(FIRE[4]), hex(FIRE[1]), ph).o((1.0 - ph) * low));
    }
    //  its nose: smoke blown back over its head with each breath; a flame when it is at its angriest
    let (nx, ny) = about(hinge, (x0 + NOSE[0], y0 + NOSE[1]), up);
    if d.phase == 2 {
        if anger >= 2 {
            let r = looped(&at::D_FLAME_S, time + 0.5, 12.0);
            put(c, k, (nx - r[2] / 2.0).round(), (ny + 3.0 - r[3]).round(), r, false, 1.0, plain);
        }
        let age = fract(time * 0.45) * 2.2;
        if let Some(p) = once(&at::D_SMOKE, age, 0.8) {
            putc(c, k, nx + 60.0 * age, ny - 10.0 - 26.0 * age, p, false, 0.7 * (1.0 - age / 0.8), plain);
        }
    }
    //  its roar: rings going out from its mouth
    let roar = if d.phase == 1 { d.t - 2.95 } else if d.phase == 2 && d.act == BEAM { d.act_t } else { -1.0 };
    let (mx, my) = scr(k, maw.0, maw.1);
    let dot = k.cs / TILE_PX;
    for i in 0..3 {
        let a = (roar - 0.05 - 0.16 * i as f32) / 0.7;
        if a > 0.0 && a < 1.0 {
            let r = (24.0 + 250.0 * a) * dot;
            c.ring(mx, my, r, r * 0.8, (4.0 - 3.0 * a) * dot, hex(0xf8ecd2).o(0.55 * (1.0 - a)));
        }
    }
    //  dying: bursts of fire all over it, one after another
    if dying {
        let n = (d.t / 0.11).floor();
        for j in 0..5 {
            let i = n - j as f32;
            if i >= 0.0 {
                let p = (x0 + 20.0 + 380.0 * rnd(i * 7.0 + 1.0), y0 + 20.0 + 150.0 * rnd(i * 13.0 + 5.0));
                if let Some(r) = once(&at::D_BOOM, d.t - i * 0.11, 0.5) {
                    putc(c, k, p.0, p.1, r, (i as i32) % 2 == 0, 1.0, plain);
                }
            }
        }
    }
}

/// Its head broken into pieces, falling away, turning, burning; its body and its wings going down under them.
fn wreck(c: &mut Canvas, k: &K, d: &Dragon, (x0, y0): (f32, f32), tint: [f32; 3], wing: impl Fn(&mut Canvas)) {
    let t = d.t - BREAK_AT;
    wing(c);
    for (i, (r, a)) in at::F_SHARD.iter().zip(at::F_SHARD_AT).enumerate() {
        let rn = |j: f32| rnd(i as f32 * 23.0 + j);
        let (cx, cy) = (a[0] + r[2] / 2.0, a[1] + r[3] / 2.0);
        let (vx0, vy0, spin) = ((rn(1.0) - 0.5) * 150.0 + (cx - 138.0) * 0.9, -60.0 - 170.0 * rn(2.0), (rn(4.0) - 0.5) * 420.0);
        let (x, y) = (x0 + cx + vx0 * t, y0 + cy + vy0 * t + 260.0 * t * t);
        if y < VIEW.1 + 120.0 {
            for j in 1..4 {
                let b = t - 0.07 * j as f32;
                if b > 0.0 {
                    putc(c, k, x0 + cx + vx0 * b, y0 + cy + vy0 * b + 260.0 * b * b, at::D_SMOKE[j + 1], j % 2 == 0, 0.6 - 0.12 * j as f32, [1.0; 3]);
                }
            }
            putt(c, k, x.round(), y.round(), spin * t, *r, 1.0, tint);
            putc(c, k, x, y - 8.0, looped(&at::D_FLAME_S, k.time + i as f32 * 0.21, 12.0), i % 2 == 0, 1.0, [1.0; 3]);
        }
    }
    chunks(c, k, (x0 + 150.0, y0 + 90.0), (240.0, 110.0), VIEW.1 + 80.0, t, 26, 300.0, 1.0);
    for i in 0..6 {
        let at_ = 0.04 * i as f32;
        if let Some(r) = once(&at::D_BOOM, t - at_, 0.5) {
            putc(c, k, x0 + 30.0 + 48.0 * i as f32, y0 + 70.0 + 50.0 * rnd(i as f32 + 61.0), r, i % 2 == 0, 1.0, [1.0; 3]);
        }
    }
}

/// What says what is coming: the lane it is about to fly through, and the line its beam will burn along.
pub fn warnings(c: &mut Canvas, k: &K, f: &Flight, d: &Dragon) {
    if d.phase != 2 {
        return;
    }
    let dot = k.cs / TILE_PX;
    let t = d.act_t;
    if d.act == DASH && t < DASH_AT + 0.35 {
        let (top, bot) = (vy(f.lane + 3.1), vy(f.lane - 1.6));
        let on = if fract(t * (2.5 + 2.5 * t)) < 0.55 { 1.0 } else { 0.5 };
        let a = (t / 0.4).min(1.0) * ((DASH_AT + 0.35 - t) / 0.3).clamp(0.0, 1.0);
        let (x, y) = scr(k, 0.0, top);
        c.rect(x, y, VIEW.0 * dot, (bot - top) * dot, 0.0, hex(0xff2a20).o(0.2 * a * on));
        for e in [top, bot - 2.0] {
            let (x, y) = scr(k, 0.0, e);
            c.rect(x, y, VIEW.0 * dot, 2.0 * dot, 0.0, hex(0xff6a3a).o(0.8 * a * on));
        }
        //  (arrows along it, the way it will come)
        for i in 0..7 {
            let x = VIEW.0 - md(t * 420.0 + i as f32 * 104.0, 728.0);
            for row in 0..15 {
                let off = (row as f32 - 7.0).abs();
                let (sx, sy) = scr(k, (x + off * 1.6).round(), (top + bot) / 2.0 - 21.0 + row as f32 * 3.0);
                c.rect(sx, sy, 8.0 * dot, 3.0 * dot, 0.0, hex(0xffc24a).o(0.85 * a * on));
            }
        }
    }
    if d.act == BEAM && t < BEAM_AT {
        let y = vy(f.lane);
        let q = (t / BEAM_AT).powi(2);
        let on = if fract(t * (4.0 + 8.0 * q)) < 0.55 { 1.0 } else { 0.5 };
        let h = (BEAM_H * TILE_PX * 2.0).round();
        let end = vx(k, f.x);
        let (sx, sy) = scr(k, 0.0, y - h / 2.0);
        c.rect(sx, sy, end * dot, h * dot, 0.0, hex(0xff5a1a).o((0.06 + 0.2 * q) * on));
        for e in [y - h / 2.0, y + h / 2.0 - 1.0] {
            let mut x = 0.0;
            while x < end {
                let (sx, sy) = scr(k, x, e);
                c.rect(sx, sy, 7.0 * dot, dot, 0.0, hex(0xffc24a).o((0.3 + 0.7 * q) * on));
                x += 12.0;
            }
        }
    }
}

/// Its beam: fire the width of the view, out of its mouth: red at its edges, then orange, yellow, and white down its middle, its edges
/// licking, balls of fire carried along it.
pub fn beam(c: &mut Canvas, k: &K, f: &Flight, d: &Dragon) {
    let t = d.act_t - BEAM_AT;
    if d.phase != 2 || d.act != BEAM || !(0.0..BEAM_S + 0.12).contains(&t) {
        return;
    }
    let dot = k.cs / TILE_PX;
    let (mx, my) = (vx(k, f.x) - 4.0, vy(f.y) + 3.0);
    let full = (t / 0.09).min(1.0) * ((BEAM_S + 0.12 - t) / 0.16).clamp(0.0, 1.0);
    let from = (mx - t * 5200.0).max(-8.0);
    let half = (BEAM_H * TILE_PX * full).max(1.0);
    for (n, (part, col)) in [(1.16, FIRE[1]), (1.0, FIRE[2]), (0.8, FIRE[3]), (0.58, FIRE[4]), (0.32, FIRE[5])].into_iter().enumerate() {
        let mut x = from;
        while x < mx {
            //  (narrow at its teeth, and its edge never still)
            let grow = ((mx - x) / 70.0).clamp(0.22, 1.0);
            let lick = 0.5 * sd((x + k.time * 1500.0) * 3.1 + n as f32 * 50.0) + 0.5 * sd((x + k.time * 2100.0) * 1.7 + n as f32 * 90.0);
            let h = (half * part * grow + lick * 4.0 * full).round().max(0.0);
            let (sx, sy) = scr(k, x.floor(), my.round() - h);
            c.rect(sx, sy, 6.0 * dot, 2.0 * h * dot, 0.0, hex(col));
            x += 6.0;
        }
    }
    for n in 0..9 {
        let q = fract(n as f32 / 9.0 + k.time * 2.6);
        let x = mx - (mx + 20.0) * q;
        if x > from {
            putc(c, k, x, my + 14.0 * sd(n as f32 * 130.0 + k.time * 500.0) * full, looped(&at::D_ORB_S, k.time + n as f32 * 0.1, 14.0), n % 2 == 0, 0.9 * full, [1.0; 3]);
        }
    }
    let (sx, sy) = scr(k, 0.0, 0.0);
    c.rect(sx, sy, VIEW.0 * dot, VIEW.1 * dot, 0.0, hex(FIRE[2]).o(0.12 * full));
}

/// What comes at her: balls of fire; the great ones that burst, beating quicker as they are about to; bones, in a pale light that says they
/// can be hit (world.rs draws the bones themselves, and those going back).
pub fn shots(c: &mut Canvas, g: &Game, k: &K) {
    for s in &g.shots {
        let (x, y) = (vx(k, s.x), vy(s.y));
        match s.k {
            SPARK => {
                for j in 1..3 {
                    let b = 0.045 * j as f32;
                    if s.age > b {
                        speck(c, k, vx(k, s.x - s.vx * b) - 2.0, vy(s.y - s.vy * b) - 2.0, 5.0 - 1.5 * j as f32, hex(FIRE[2]).o(0.6 - 0.2 * j as f32));
                    }
                }
                putc(c, k, x, y, at::F_SHOT[((k.time * 12.0 + s.y * 3.0) as usize) % 4], false, 1.0, [1.0; 3]);
            }
            BURSTER => {
                let near = (s.age / 1.15).clamp(0.0, 1.0);
                light(c, k, x, y, 1, FIRE[3], 0.6 * (0.8 + 0.2 * sd(k.time * (900.0 + 1800.0 * near))));
                putc(c, k, x, y, at::F_SHOT[4 + ((k.time * (12.0 + 12.0 * near)) as usize) % 4], false, 1.0, [1.0; 3]);
                if near > 0.55 && fract(k.time * 14.0) < 0.5 {
                    let (sx, sy) = scr(k, x, y);
                    let dot = k.cs / TILE_PX;
                    c.ring(sx, sy, 17.0 * dot, 17.0 * dot, 2.0 * dot, hex(FIRE[4]).o(0.9));
                }
            }
            _ => {}
        }
    }
}
