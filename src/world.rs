//! What is in the view: the sky and what is far away, the ground, what is on it, the critters and Peek.

use crate::canvas::*;
use crate::fx::{Particles, Shape};
use crate::game::{Game, GRAB_S, OVER, PLAY, SHOT_G, SLASH_FAR, SLASH_NEAR, SWING_S, VICTORY, WON};
use crate::scene::{cd, fract, md, pk, rnd, sd, Scene, K};

/// How tall the sheet of pictures is, in its own pixels: ten rows of her, 66 each, three left empty, two of fish, and the critters (see `critter`).
use crate::atlas::{self as at, SHEET_H, SHEET_W};
use crate::scene::TILE_PX;

/// A piece of the sheet (its left, top, width and height, in its own pixels), its middle at (x, y): on the view's pixels, one of them to one of
/// its own, and turned round if `flip`.
pub fn sprite(c: &mut Canvas, k: &K, x: f32, y: f32, at: [f32; 4], flip: bool) {
    let dot = k.cs / crate::scene::TILE_PX;
    let [sx, sy, sw, sh] = at;
    let left = k.fx0 + ((x - k.fx0) / dot - sw / 2.0).round() * dot;
    let top = k.fy0 + k.jy + ((y - k.fy0 - k.jy) / dot - sh / 2.0).round() * dot;
    let (u0, u1) = if flip { (sx + sw, sx) } else { (sx, sx + sw) };
    c.image(left, top, sw * dot, sh * dot, [u0 / SHEET_W, sy / SHEET_H, u1 / SHEET_W, (sy + sh) / SHEET_H], 1.0);
}

pub fn draw(c: &mut Canvas, s: &mut Scene, g: &Game, k: &K) {
    //  (in the air the far-off goes by under them, and the ground drops out of the view: see flight_art.rs)
    let far = air::sky_k(g, k);
    backdrop(c, s, g, &far);
    haze(c, g, &far);
    weather(c, s, g, k);
    air::clouds(c, g, k, false);
    let flown = g.fly.as_ref().zip(g.dragon.as_ref());
    let bursting = flown.filter(|(_, d)| d.phase == 1 && d.t < 2.0);
    if let Some((f, d)) = bursting {
        air::dragon(c, k, f, d);
    }
    let under = K { jy: k.jy + air::sunk(g) * k.cs / TILE_PX, ..*k };
    if air::sunk(g) < 149.0 {
        ground(c, g, &under);
        hazards(c, s, g, &under);
    }
    if let (Some((f, d)), None) = (flown, bursting) {
        air::warnings(c, k, f, d);
        air::dragon(c, k, f, d);
    }
    dragon(c, g, &under);
    lava(c, g, k);
    pickups(c, g, k);
    for (i, e) in g.foes_seen().enumerate() {
        critter(c, g, k, i, e);
    }
    drops(c, g, k);
    if !g.airborne() {
        her_shadow(c, g, k);
    }
    air::clouds(c, g, k, true);
    air::aura(c, g, k);
    //  (a second jump, off nothing: she goes right round, head over heels, an eighth of a turn at a time; there are pictures of her doing it,
    //  what she holds is turned with her)
    let spin = g.p.spin > 0.0;
    if spin {
        let eighths = ((1.0 - g.p.spin / crate::game::SPIN_S) * 8.0).floor();
        let (x, y) = (((g.p.x - k.cam) * TILE_PX).round(), vy(g.p.y) - 29.0 * if g.p.big > 0.0 { 1.5 } else { 1.0 });
        let (x, y) = scr(k, x, y);
        c.push_turn(x, y, eighths * 45.0 * g.p.dir);
    }
    club(c, s, g, k, true);
    if spin {
        c.pop();
    }
    peek(c, s, g, k);
    bubble(c, g, k);
    if !spin {
        club(c, s, g, k, false);
    }
    breath(c, g, k);
    shots(c, g, k);
    if let Some((f, d)) = flown {
        air::shots(c, g, k);
        air::beam(c, k, f, d);
    }
    blows(c, s, g, k);
    bursts(c, s, g, k);
    edges(c, s, g, k);
}

#[path = "flight_art.rs"]
mod air;

/// How much of each land is here: the meadow's is what the others leave.
fn lands_here(k: &K) -> [f32; 6] {
    let bi = k.bi;
    [(1.0 - bi[1] - bi[2] - bi[3] - bi[4] - bi[5]).clamp(0.0, 1.0), bi[1], bi[2], bi[3], bi[4], bi[5]]
}

/// What the sky does, over what is far off: over the ice the northern lights, two ribbons of them that fold and drift; over the meadow by
/// day the sun's rays, and by night fireflies; over the desert the sun's glare; over the city two searchlights that sweep; over the wasteland
/// lightning, now and then. And at night, where there is a sky, now and then a star falls.
fn sky_show(c: &mut Canvas, k: &K) {
    let K { cs, time, cam, nt, bi, .. } = *k;
    let dot = cs / TILE_PX;
    let (vw, vh) = VIEW;
    let lands = lands_here(k);
    let open = (1.0 - bi[3] - bi[4]).clamp(0.0, 1.0);
    let day = (1.0 - 2.0 * nt).clamp(0.0, 1.0);
    let night = (2.0 * nt - 1.0).clamp(0.0, 1.0);
    //  the northern lights (brighter by night)
    if lands[1] > 0.01 {
        for band in 0..2 {
            let bf = band as f32;
            let col = [hex(0x5ef0a8), hex(0xb48cff)][band];
            let mut x = 0.0;
            while x < vw {
                let wx = x + cam * 3.0;
                let top = (34.0 + 40.0 * bf + 13.0 * sd(wx * 1.3 + time * 22.0 + bf * 140.0) + 19.0 * sd(wx * 0.45 - time * 13.0 + bf * 60.0)).round();
                let tall = (60.0 + 28.0 * sd(wx * 2.1 + time * 31.0 + bf * 90.0)).round();
                let o = lands[1] * (0.3 + 0.16 * sd(wx * 3.7 + time * 50.0)) * (0.45 + 0.55 * nt);
                let (sx, sy) = scr(k, x, top);
                let stops = [(0.0, col.o(0.0)), (0.2, col.o(o)), (1.0, col.o(0.0))];
                c.rect(sx, sy, 4.0 * dot, tall * dot, 0.0, Paint::Linear([sx, sy], [sx, sy + tall * dot], &stops));
                x += 4.0;
            }
        }
    }
    //  the sun's rays, fanned out below it, each coming and going
    let (sunx, suny) = ((14.6 * TILE_PX).round(), (1.9 * TILE_PX).round());
    let rays = (lands[0] + 0.7 * lands[2]) * day;
    if rays > 0.01 {
        let (sx, sy) = scr(k, sunx, suny);
        for i in 0..7 {
            let f = i as f32;
            let o = rays * (0.07 + 0.05 * sd(time * 35.0 + f * 80.0));
            let (len, wide) = (430.0 * dot, (10.0 + 8.0 * (i % 3) as f32) * dot);
            c.push_turn(sx, sy, 96.0 + f * 13.0 + 2.5 * sd(time * 14.0 + f * 50.0));
            let stops = [(0.0, hex(0xfff6d0).o(0.0)), (0.12, hex(0xfff6d0).o(o)), (1.0, hex(0xfff6d0).o(0.0))];
            c.rect(sx, sy - wide / 2.0, len, wide, 0.0, Paint::Linear([sx, sy], [sx + len, sy], &stops));
            c.pop();
        }
    }
    if lands[2] * day > 0.01 {
        light(c, k, sunx, suny, 2, 0xffe6a8, 0.55 * lands[2] * day);
    }
    //  fireflies, low over the meadow at night: each wanders, and its light comes and goes
    let flies = lands[0] * night;
    if flies > 0.01 {
        for i in 0..12 {
            let f = i as f32;
            let x = md(f * 71.3 + 90.0 * rnd(f + 800.0) - cam * TILE_PX * 0.8, vw + 40.0) - 20.0 + 14.0 * sd(time * 40.0 + f * 77.0);
            let y = vh - 96.0 - 70.0 * rnd(f + 810.0) + 10.0 * sd(time * 55.0 + f * 31.0);
            let o = flies * sd(time * 110.0 + f * 100.0).max(0.0);
            light(c, k, x, y, 0, 0xd8ff6a, 0.75 * o);
            speck(c, k, x - 1.0, y - 1.0, 2.0, hex(0xf4ffb0).o(o));
        }
    }
    //  a falling star: one every nine seconds or so, a streak down the sky, a different way each time
    let n = (time / 9.0).floor();
    let t = (time - n * 9.0) / 0.7;
    if t < 1.0 && nt * open > 0.3 {
        let (x0, y0) = (vw * (0.15 + 0.6 * rnd(n + 900.0)), 14.0 + 50.0 * rnd(n + 910.0));
        for j in 0..9 {
            let jf = j as f32;
            let tt = t - jf * 0.02;
            if tt > 0.0 {
                speck(c, k, x0 + 230.0 * tt, y0 + 100.0 * tt, if j < 2 { 2.0 } else { 1.0 }, WHITE.o(nt * open * (1.0 - t) * (1.0 - jf / 9.0)));
            }
        }
    }
    //  the city's searchlights, from behind its towers
    if bi[4] > 0.01 {
        for i in 0..2 {
            let f = i as f32;
            let (sx, sy) = scr(k, md(vw * (0.22 + 0.5 * f) - cam * 4.0, vw + 80.0) - 40.0, vh - 60.0);
            let (len, wide) = (360.0 * dot, 16.0 * dot);
            let col = [k.neon_a, k.neon_b][i];
            c.push_turn(sx, sy, -90.0 + 30.0 * sd(time * 17.0 + f * 130.0));
            let stops = [(0.0, col.o(0.2 * bi[4])), (1.0, col.o(0.0))];
            c.rect(sx, sy - wide / 2.0, len, wide, 0.0, Paint::Linear([sx, sy], [sx + len, sy], &stops));
            c.pop();
        }
    }
    //  lightning over the wasteland: the whole sky lit for a moment (twice: it flickers), and the bolt itself, a crooked line down it
    if bi[5] > 0.01 {
        let n = ((time + 3.0) / 7.3).floor();
        let t = time + 3.0 - n * 7.3;
        let lit = if t < 0.12 { 1.0 } else if t < 0.2 { 0.2 } else if t < 0.26 { 0.8 } else if t < 0.7 { 0.5 * (1.0 - (t - 0.26) / 0.44) } else { 0.0 };
        if lit > 0.0 {
            let (sx, sy) = scr(k, 0.0, 0.0);
            c.rect(sx, sy, vw * dot, vh * dot, 0.0, hex(0xffe8e0).o(0.2 * lit * bi[5]));
            if t < 0.26 {
                let (mut x, mut y) = (vw * (0.15 + 0.7 * rnd(n + 950.0)), 0.0);
                for j in 0..9 {
                    let jf = j as f32;
                    let (nx, ny) = (x + (rnd(n * 7.0 + jf) - 0.5) * 44.0, y + 14.0 + 16.0 * rnd(n * 3.0 + jf + 20.0));
                    let (a, b) = (scr(k, x.round(), y.round()), scr(k, nx.round(), ny.round()));
                    c.line(a.0, a.1, b.0, b.1, 2.0 * dot, hex(0xfff4f0).o(lit * bi[5]));
                    (x, y) = (nx, ny);
                }
            }
        }
    }
}

/// The air between what is far off and the ground she runs on: paler towards the ground where there is a sky, lit from below by the lava in
/// the cave and by the signs in the city, and thick with dust in the wasteland. It sets the ground apart from what is behind it.
fn haze(c: &mut Canvas, _g: &Game, k: &K) {
    let lands = lands_here(k);
    let (vw, vh) = VIEW;
    let dot = k.cs / TILE_PX;
    let (sx, sy) = scr(k, 0.0, vh * 0.42);
    let h = vh * 0.58 * dot;
    let night = 1.0 - 0.6 * k.nt;
    for (land, col, o) in [(0, mix(k.sky_b, WHITE, 0.5), 0.2 * night), (1, hex(0xdff0ff), 0.24 * night), (2, hex(0xffe2b0), 0.24 * night), (3, k.lavc, 0.2), (4, k.neon_b, 0.16), (5, hex(0xb06a50), 0.2)] {
        if lands[land] > 0.01 {
            let stops = [(0.0, col.o(0.0)), (1.0, col.o(o * lands[land]))];
            c.rect(sx, sy, vw * dot, h, 0.0, Paint::Linear([sx, sy], [sx, sy + h], &stops));
        }
    }
}

/// Over everything in the view: its edges a little darker than its middle (so the eye stays on her); red at the edges for a moment when she
/// is hurt, and a slow red pulse there while she is on her last heart.
fn edges(c: &mut Canvas, s: &Scene, g: &Game, k: &K) {
    let (vw, vh) = VIEW;
    let dot = k.cs / TILE_PX;
    let (x0, y0) = scr(k, 0.0, 0.0);
    let (w, h) = (vw * dot, vh * dot);
    let hurt = if s.t_hurt >= 0.0 { (1.0 - (s.time - s.t_hurt) / 0.5).clamp(0.0, 1.0) } else { 0.0 };
    let last = if g.state == PLAY && g.hearts == 1 { 0.5 + 0.5 * sd(k.time * 200.0) } else { 0.0 };
    let red = (0.5 * hurt * hurt + 0.16 * last).min(0.6);
    for (col, o, deep) in [(BLACK, 0.3, 0.2), (hex(0xff2030), red, 0.26)] {
        if o <= 0.003 {
            continue;
        }
        let (dx, dy) = (w * deep, h * deep * 1.2);
        let stops = [(0.0, col.o(o)), (1.0, col.o(0.0))];
        c.rect(x0, y0, dx, h, 0.0, Paint::Linear([x0, y0], [x0 + dx, y0], &stops));
        c.rect(x0 + w - dx, y0, dx, h, 0.0, Paint::Linear([x0 + w, y0], [x0 + w - dx, y0], &stops));
        let stops = [(0.0, col.o(o * 0.8)), (1.0, col.o(0.0))];
        c.rect(x0, y0, w, dy, 0.0, Paint::Linear([x0, y0], [x0, y0 + dy], &stops));
        c.rect(x0, y0 + h - dy, w, dy, 0.0, Paint::Linear([x0, y0 + h], [x0, y0 + h - dy], &stops));
    }
}

/// A shadow on the ground under something `up` tiles over it: `wide` pixels across at its fullest, smaller and fainter the higher the thing is.
fn shadow(c: &mut Canvas, k: &K, x: f32, ground: f32, up: f32, wide: f32) {
    let far = (up / 4.5).clamp(0.0, 1.0);
    let w = (wide * (1.0 - 0.55 * far)).round();
    let (px, py) = (vx(k, x), vy(ground));
    let dark = hex(0x0a0814);
    let (a, b) = (scr(k, px - (w / 2.0).round(), py - 1.0), k.cs / TILE_PX);
    c.rect(a.0, a.1, w * b, 3.0 * b, 0.0, dark.o(0.3 * (1.0 - 0.6 * far)));
    c.rect(a.0 + 3.0 * b, a.1 - b, (w - 6.0).max(1.0) * b, 5.0 * b, 0.0, dark.o(0.2 * (1.0 - 0.6 * far)));
}

/// The view, in its own pixels.
const VIEW: (f32, f32) = (672.0, 374.0);

/// A piece of the sheet, its top left corner at (lx, ly) of the view's own pixels: one of them to one of its own. Turned round if `flip`,
/// seen through by `alpha`, its colours multiplied by `tint`.
fn put(c: &mut Canvas, k: &K, lx: f32, ly: f32, r: [f32; 4], flip: bool, alpha: f32, tint: [f32; 3]) {
    if alpha <= 0.003 || lx + r[2] <= 0.0 || lx >= VIEW.0 || ly + r[3] <= 0.0 || ly >= VIEW.1 {
        return;
    }
    let dot = k.cs / TILE_PX;
    let (u0, u1) = if flip { (r[0] + r[2], r[0]) } else { (r[0], r[0] + r[2]) };
    c.image_tint(k.fx0 + lx * dot, k.fy0 + k.jy + ly * dot, r[2] * dot, r[3] * dot, [u0 / SHEET_W, r[1] / SHEET_H, u1 / SHEET_W, (r[1] + r[3]) / SHEET_H], alpha, tint);
}

/// A part of a picture of the sheet.
fn sub(r: [f32; 4], x: f32, y: f32, w: f32, h: f32) -> [f32; 4] {
    [r[0] + x, r[1] + y, w, h]
}

/// A picture laid over a box of the view (its pixels) again and again, its own corner at (ox, oy).
fn tile(c: &mut Canvas, k: &K, t: [f32; 4], x0: f32, x1: f32, y0: f32, y1: f32, ox: f32, oy: f32, flip: bool) {
    let (x0, x1, y0, y1) = (x0.max(0.0), x1.min(VIEW.0), y0.max(0.0), y1.min(VIEW.1));
    let mut y = y0;
    while y < y1 {
        let v = (y - oy).rem_euclid(t[3]);
        let h = (t[3] - v).min(y1 - y);
        let mut x = x0;
        while x < x1 {
            let u = (x - ox).rem_euclid(t[2]);
            let w = (t[2] - u).min(x1 - x);
            put(c, k, x, y, if flip { [t[0] + t[2] - u - w, t[1] + v, w, h] } else { [t[0] + u, t[1] + v, w, h] }, flip, 1.0, [1.0; 3]);
            x += w;
        }
        y += h;
    }
}

/// How much of each land's picture of a thing to lay, one over the last, so that together they are whole: `w` how much of each land there is
/// here, `has` whether the thing is in that land at all.
fn fades(w: [f32; 6], has: [bool; 6]) -> [f32; 6] {
    let mut out = [0.0; 6];
    let mut sum = 0.0;
    for i in 0..6 {
        if has[i] && w[i] > 0.004 {
            sum += w[i];
            out[i] = w[i] / sum;
        }
    }
    let all = sum.min(1.0);
    out.map(|a| if a >= 0.999 { all } else { a })
}

/// The sky, and what is far away: stars at night, a sun that is a moon by then, clouds, mountains and hills going by slower than the ground,
/// and nearer a line of trees or what the land has instead. Pictures of the sheet, all of it (assets/make_world.py), laid on the view's own
/// pixels; the sky is bands of colour with wisps across it.
fn backdrop(c: &mut Canvas, _s: &Scene, g: &Game, k: &K) {
    let K { cs, fx0, fy0, fw, jy, time, cam, nt, bi, .. } = *k;
    let px = TILE_PX;
    let dot = cs / px;
    let (vw, vh) = VIEW;
    let band = |c: &mut Canvas, ly: f32, h: f32, col: Col| c.rect(fx0, fy0 + jy + ly * dot, fw, h * dot, 0.0, col);
    for i in 0..12 {
        let f = i as f32;
        let y = (f * vh / 12.0).round();
        band(c, y, ((f + 1.0) * vh / 12.0).round() - y, mix(k.sky_a, k.sky_b, f / 11.0));
    }
    //  wisps: long thin streaks, a few pixels deep, drifting
    let open = (1.0 - bi[3] - bi[4]).clamp(0.0, 1.0);
    for i in 0..10 {
        let f = i as f32;
        let wx = ((md(f * 97.0 + 60.0 * rnd(f + 500.0) - cam * 1.1 - time * 1.5, vw + 300.0)) - 200.0).round();
        let wy = (40.0 + 21.0 * f + 12.0 * rnd(f + 510.0)).round();
        let len = (90.0 + 110.0 * rnd(f + 520.0)).round();
        let col = mix(mix(k.sky_a, k.sky_b, (wy / vh + 0.25).min(1.0)), WHITE, 0.16 * open + 0.05);
        for (dx, dy, w) in [(0.0, 0.0, len), (14.0, -2.0, len * 0.6), (-10.0, 2.0, len * 0.75), (30.0, 4.0, len * 0.35)] {
            c.rect(fx0 + (wx + dx) * dot, fy0 + jy + (wy + dy) * dot, w.round() * dot, 2.0 * dot, 0.0, col);
        }
    }
    for i in 0..16 {
        let f = i as f32;
        let o = nt * (1.0 - bi[3]) * (0.5 + 0.4 * sd(time * 90.0 + f * 70.0));
        let big = if rnd(f * 3.0 + 3.0) > 0.7 { 2.0 } else { 1.0 };
        c.rect(fx0 + (rnd(f * 3.0 + 1.0) * vw).round() * dot, fy0 + jy + (rnd(f * 3.0 + 2.0) * vh * 0.55).round() * dot, big * dot, big * dot, 0.0, WHITE.o(o));
    }
    //  how much of each land is here, and the night on what is far off
    let lands = [(1.0 - bi[1] - bi[2] - bi[3] - bi[4] - bi[5]).clamp(0.0, 1.0), bi[1], bi[2], bi[3], bi[4], bi[5]];
    let nk = nt * open;
    let night = [1.0 - 0.55 * nk, 1.0 - 0.48 * nk, 1.0 - 0.25 * nk];
    let plain = [1.0; 3];
    let at_x = |t: f32| (t * px).round();

    let (sunx, suny) = (at_x(14.6), at_x(1.9));
    let sun_o = 0.95 * open * (1.0 - 0.4 * bi[5]);
    put(c, k, sunx - 36.0, suny - 36.0, at::SUN[0], false, sun_o * (1.0 - 2.0 * nt).clamp(0.0, 1.0), plain);
    //  (Akane's blood moon: as it comes on the moon grows to near twice its size and goes red, in a red light)
    let blood = g.moon();
    if blood > 0.0 {
        let o = sun_o * (2.0 * nt - 1.0).clamp(0.0, 1.0);
        let side: f32 = (72.0_f32 * (1.0 + 0.9 * blood)).round();
        let (mx, my) = (fx0 + (sunx - side / 2.0).round() * dot, fy0 + jy + (suny - side / 2.0 + 10.0 * blood).round() * dot);
        c.ellipse(mx + side * dot / 2.0, my + side * dot / 2.0, side * dot * (0.62 + 0.03 * sd(time * 120.0)), hex(0xff2a3a).o(0.22 * blood * o));
        let r = at::MOON[0];
        c.image_tint(mx, my, side * dot, side * dot, [r[0] / SHEET_W, r[1] / SHEET_H, (r[0] + r[2]) / SHEET_W, (r[1] + r[3]) / SHEET_H], o, [1.0, 1.0 - 0.72 * blood, 1.0 - 0.78 * blood]);
    } else {
        put(c, k, sunx - 36.0, suny - 36.0, at::MOON[0], false, sun_o * (2.0 * nt - 1.0).clamp(0.0, 1.0), plain);
    }

    sky_show(c, k);

    //  the city: a low sun in bands, and towers far off with lit floors and a light that blinks on each mast
    if bi[4] > 0.01 {
        put(c, k, at_x(12.6) - 75.0, at_x(3.6) - 75.0, at::CITY_SUN[0], false, bi[4], plain);
        for i in 0..11 {
            let f = i as f32;
            let r = at::FAR_TOWER[(i % 3) * 2 + if fract(time * 0.8 + f * 0.37) < 0.5 { 1 } else { 0 }];
            put(c, k, at_x(md(f * 2.7 + 1.2 * rnd(f + 400.0) - cam * 0.12, 29.7) - 3.0), vh - r[3], r, false, bi[4], plain);
        }
    }
    //  mountains, far off and slow: peaks with snow on them (more of it over the ice, none in the wasteland), flat-topped mesas over the desert
    let mf = fades(lands, [true, true, true, false, false, true]);
    for i in 0..6 {
        let f = i as f32;
        let mx = at_x(md(f * 5.6 - cam * 0.07, 33.6) - 6.0);
        let drop = ((1.0 - rnd(f + 90.0)) * 76.0).round();
        for (land, pic) in [(0, 0), (1, 1), (2, 2), (5, 3)] {
            let r = at::MOUNTAIN[pic];
            put(c, k, mx - r[2] / 2.0, vh - r[3] + drop + (k.sink * 0.22).round(), r, i % 2 == 1, mf[land], night);
        }
    }
    for i in 0..5 {
        let f = i as f32;
        let r = at::CLOUD[i % 2];
        put(c, k, at_x(md(f * 5.3 + 2.0 - cam * 0.12, 25.0) - 3.5) - 48.0, at_x(1.0 + 1.1 * rnd(f + 40.0) + (i % 2) as f32 * 1.3) - 30.0, r, false, 0.34 * (1.0 - 0.55 * nt) * open, plain);
    }
    let hf = fades(lands, [true; 6]);
    for i in 0..7 {
        let f = i as f32;
        let hx = at_x(md(f * 4.4 - cam * 0.3, 30.8) - 6.0);
        let top = vh + (k.sink * 0.5).round() + (0.6 * px - (2.4 + 1.8 * rnd(f + 70.0)) * px).round();
        for land in 0..6 {
            let r = at::HILL[land];
            put(c, k, hx - r[2] / 2.0, top, r, i % 2 == 1, hf[land], night);
        }
    }

    //  a line of trees nearer by, their feet behind the ground: round ones over the meadow, firs with snow on them over the ice, tall
    //  cactuses over the desert; in the cave a spike of rock from the floor and one from the roof; in the city dark towers, a sign down the
    //  side of each that flickers; in the wasteland the bones of giants, every third one a horned skull on its neck, the others ribs
    for i in 0..9 {
        let f = i as f32;
        let tx = at_x(md(f * 3.1 + 1.4 * rnd(f + 120.0) - cam * 0.45, 27.9) - 4.0);
        let size = if rnd(f + 130.0) > 0.5 { 0 } else { 1 };
        let drop = (rnd(f + 140.0) * 22.0).round();
        let stand = |c: &mut Canvas, r: [f32; 4], alpha: f32, tint: [f32; 3]| put(c, k, tx - (r[2] / 2.0).floor(), vh - r[3] + drop + (k.sink * 0.72).round(), r, i % 2 == 1, alpha, tint);
        stand(c, at::TREE[size], lands[0], night);
        stand(c, at::FIR[size], bi[1], night);
        stand(c, at::SAGUARO[size], bi[2], night);
        stand(c, at::SPIKE_UP[size], bi[3], plain);
        put(c, k, tx + at_x(1.3) - 30.0, 14.0, at::SPIKE_DOWN[size], false, bi[3], plain);
        let dim = (sd(time * 130.0 + f * 77.0) * 6.0 + 5.2) < 0.5;
        stand(c, at::TOWER[(i % 2) * 2 + dim as usize], bi[4], plain);
        stand(c, if i % 3 == 0 { at::SKULL[0] } else { at::RIBS[0] }, bi[5], night);
    }

    //  the wasteland, nearer than its bones: what was raised here. Standing stones, a sign cut in each that still glows and falters; between
    //  them crosses of black wood set upside down, leaning; and round the sun a ring and a triangle
    if bi[5] > 0.01 {
        put(c, k, sunx - 62.0, suny - 62.0, at::SIGIL[0], false, 0.55 * bi[5], plain);
        for o in 0..6 {
            let f = o as f32;
            let ox = at_x(md(f * 5.3 + 2.0 * rnd(f + 300.0) - cam * 0.55, 31.8) - 3.0);
            let drop = (rnd(f + 310.0) * 40.0).round();
            let (r, flip) = if o % 2 == 0 {
                (at::STONE[(if o % 4 == 0 { 0 } else { 2 }) + (sd(time * 70.0 + f * 47.0) < -0.3) as usize], false)
            } else {
                (at::CROSS[(o % 4 == 3) as usize], rnd(f + 320.0) < 0.5)
            };
            put(c, k, ox - (r[2] / 2.0).floor(), vh - r[3] + drop + k.sink.round(), r, flip, bi[5], night);
        }
    }

    //  the cave's roof, nearer: rock with teeth, and under everything the lava's light and the lava itself, down in the pits
    if bi[3] > 0.01 {
        c.push_alpha(bi[3]);
        let glow = mix(k.sky_b, k.lavc, 0.5);
        for i in 0..6 {
            let f = i as f32;
            band(c, vh - 150.0 + f * 25.0, 25.0, mix(mix(k.sky_a, k.sky_b, 0.6), glow, (f + if fract(time * 1.5) < 0.5 { 0.0 } else { 0.3 }) / 5.3));
        }
        band(c, 0.0, 16.0, hex(0x2e222c));
        for i in 0..16 {
            let f = i as f32;
            let l = rnd(f + 310.0) * rnd(f + 311.0);
            let r = at::TOOTH[if l > 0.45 { 0 } else if l > 0.15 { 1 } else { 2 }];
            put(c, k, at_x(md(f * 1.55 + 0.9 * rnd(f + 300.0) - cam * 0.8, 24.8) - 3.0) - (r[2] / 2.0).floor(), 15.0, r, false, bi[3], plain);
        }
        band(c, vh - 19.0, 19.0, mix(k.lavc, hex(0x7a0c00), 0.3));
        band(c, vh - 19.0, 3.0, if fract(time * 2.0) < 0.5 { k.lavh } else { mix(k.lavh, k.lavc, 0.35) });
        for i in 0..9 {
            let t = fract(time * 0.1 + i as f32 * 0.137);
            c.rect(fx0 + (t * vw * 1.1 - 0.05 * vw).round() * dot, fy0 + jy + (vh - 13.0 + 3.0 * (i % 3) as f32) * dot, (18.0 + 12.0 * (i % 2) as f32) * dot, 2.0 * dot, 0.0, k.lavh.o(if t > 0.08 && t < 0.92 { 0.8 } else { 0.0 }));
        }
        c.pop_alpha();
    }
}

/// What is on the air: snow over the ice, seeds over the meadow, sand on the wind over the desert, sparks rising in the cave, rain in the city
/// (lit by its signs), dust and ash in the wasteland.
fn weather(c: &mut Canvas, s: &mut Scene, g: &Game, k: &K) {
    let K { cs: _, u, fx0, fy0, fw, fh, time, .. } = *k;
    let bio = g.bio;
    s.em[0].draw(c, &Particles { at: (fx0 + fw / 2.0, fy0 - 6.0), area: (fw * 1.1, 6.0), count: 90, life: (3.0, 6.0), speed: (50.0, 110.0), direction: 100.0, spread: 24.0, size: (3.5 * u, 2.0 * u), colors: (WHITE, hex(0xeaf4ff)), opacity: (0.85, 0.85), ..Default::default() }, time, bio == 1, None);
    s.em[1].draw(c, &Particles { at: (fx0 + fw * 1.05, fy0 + fh * 0.5), area: (6.0, fh * 0.8), count: 16, life: (6.0, 10.0), speed: (25.0, 60.0), direction: 184.0, spread: 30.0, gravity: (0.0, 3.0), size: (3.0 * u, 2.0 * u), colors: (WHITE, hex(0xfff2b0)), opacity: (0.7, 0.7), ..Default::default() }, time, bio == 0 && g.nite < 0.6, None);
    s.em[2].draw(c, &Particles { at: (fx0 + fw * 1.05, fy0 + fh * 0.55), area: (6.0, fh * 0.9), count: 70, life: (1.6, 3.0), speed: (260.0, 480.0), direction: 178.0, spread: 10.0, gravity: (0.0, 25.0), size: (2.6 * u, 1.4 * u), colors: (k.sand, WHITE), opacity: (0.45, 0.45), ..Default::default() }, time, bio == 2, None);
    //  and when its wind gets up: sand in streaks right across the view, and the air the colour of it
    if g.wind > 0.01 {
        c.rect(fx0, fy0 + k.jy, fw, fh, 0.0, k.sand.o(0.14 * g.wind));
        s.em[13].draw(c, &Particles { at: (fx0 + fw * 1.1, fy0 + fh * 0.5), area: (10.0, fh * 1.1), count: 150, life: (0.5, 0.9), speed: (900.0 * k.cs / 48.0, 1500.0 * k.cs / 48.0), direction: 176.0, spread: 8.0, gravity: (0.0, 30.0), size: (4.0 * u, 3.0 * u), colors: (k.sand, WHITE), opacity: (0.75 * g.wind, 0.75 * g.wind), shape: Shape::Spark, ..Default::default() }, time, true, None);
    }
    s.em[3].draw(c, &Particles { at: (fx0 + fw / 2.0, fy0 + fh), area: (fw, 6.0), count: 60, life: (1.6, 3.6), speed: (40.0, 150.0), direction: -90.0, spread: 36.0, gravity: (0.0, -30.0), size: (3.4 * u, 1.0 * u), colors: (k.lavh, k.lavc), opacity: (0.9, 0.9), shape: Shape::Spark, ..Default::default() }, time, bio == 3, None);
    s.em[4].draw(c, &Particles { at: (fx0 + fw * 0.55, fy0 - 6.0), area: (fw * 1.2, 6.0), count: 110, life: (0.7, 1.2), speed: (620.0, 860.0), direction: 100.0, spread: 3.0, size: (3.2 * u, 2.4 * u), colors: (k.neon_a, k.neon_b), opacity: (0.55, 0.55), shape: Shape::Spark, ..Default::default() }, time, bio == 4, None);
    //  Akane's: red petals on the air, in every land
    s.em[24].draw(c, &Particles { at: (fx0 + fw * 0.6, fy0 - 6.0), area: (fw * 1.3, 6.0), count: 34, life: (5.0, 9.0), speed: (35.0, 90.0), direction: 115.0, spread: 40.0, gravity: (-6.0, 4.0), size: (4.5 * u, 2.5 * u), colors: (hex(0xff3b4a), hex(0xff9aa8)), opacity: (0.85, 0.85), shape: Shape::Square, ..Default::default() }, time, g.who == 1, None);
    s.em[5].draw(c, &Particles { at: (fx0 + fw * 1.05, fy0 + fh * 0.5), area: (6.0, fh), count: 60, life: (2.4, 4.5), speed: (140.0, 300.0), direction: 176.0, spread: 14.0, gravity: (0.0, 12.0), size: (3.0 * u, 1.6 * u), colors: (k.dust, hex(0x6a5c50)), opacity: (0.5, 0.5), ..Default::default() }, time, bio == 5, None);
}

/// The ground, built of pictures of the sheet (assets/make_world.py): a tile of what it is inside, laid again and again where it is in the
/// world (so it stays put as the view goes by, and two stretches side by side agree); what lies on it along its top (but not over a pool let
/// into it); and down each side that stands over lower ground or a pit, its edge. Then what grows on it, and the ledges.
fn ground(c: &mut Canvas, g: &Game, k: &K) {
    let K { cs, u, fx0, fy0, jy, time, cam, .. } = *k;
    let camp = (cam * TILE_PX).round();
    let wx = |t: f32| (t * TILE_PX).round() - camp;
    let wy = |t: f32| ((10.0 - t) * TILE_PX).round();
    let frame = |b: usize| if b == 3 { ((time * 1.6).floor() % 2.0) as usize } else if b == 4 { ((time * 2.5).floor() % 2.0) as usize } else { 0 };
    for gr in &g.ground {
        let b = gr.b as usize;
        let gx = fx0 + (gr.x as f32 - cam) * cs;
        let gy = fy0 + (10.0 - gr.h as f32) * cs + jy;
        let (gw, id) = (gr.w as f32, gr.id as f32);
        let (x0, x1, top) = (wx(gr.x as f32), wx((gr.x + gr.w) as f32), wy(gr.h as f32));
        if x1 > 0.0 && x0 < VIEW.0 {
            tile(c, k, at::FILL[b * 2 + frame(b)], x0, x1, top, VIEW.1, -camp, 0.0, false);
            if gr.l < gr.h {
                tile(c, k, at::WALL[b], x0, x0 + 12.0, top + 6.0, if gr.l > 0 { wy(gr.l as f32) } else { VIEW.1 }, x0, 0.0, false);
            }
            if gr.r < gr.h {
                tile(c, k, at::WALL[b], x1 - 12.0, x1, top + 6.0, if gr.r > 0 { wy(gr.r as f32) } else { VIEW.1 }, x1 - 12.0, 0.0, true);
            }
            //  what lies on it, in the stretches between its pools
            let mut from = x0;
            let pw = gr.lw.abs();
            if pw > 0.0 {
                for start in [gr.lx, gr.lx + 3.1].into_iter().take(if gr.lw < 0.0 { 2 } else { 1 }) {
                    let (a, z) = (wx(gr.x as f32 + start), wx(gr.x as f32 + start + pw));
                    tile(c, k, at::CAP[b], from, a, top - 8.0, top + 20.0, -camp, top - 8.0, false);
                    from = z;
                }
            }
            tile(c, k, at::CAP[b], from, x1, top - 8.0, top + 20.0, -camp, top - 8.0, false);
        }
        if !gr.deco {
            continue;
        }
        //  what grows on it, four things a stretch: a tuft (of grass; of ice; dry; shards of crystal), a bloom on a stalk (a flower; a frost
        //  flower; a desert one; a mushroom that glows), a lump (a stone; a heap of snow; sandstone; a boulder), the land's own thing (a
        //  toadstool; spikes of ice, of hot rock, of bone; a dry bush; a lit sign), or a fern (a bare twig; a thorn; a crystal). Pictures of the
        //  sheet (make_sprites.py's `deco`), two of each: two sorts of it, or it swaying, or its light flickering.
        for d in 0..4 {
            let df = d as f32;
            let x = gx + (0.35 + (gw - 0.7) * rnd(id * 7.0 + df * 13.0)) * cs;
            let kind = (rnd(id * 3.0 + df * 5.0) * 5.0).floor().min(4.0);
            let sort = ((gr.id + d) % 2) as f32;
            let frame = if kind == 2.0 || (b == 0 && (kind == 1.0 || kind == 3.0)) || (b == 4 && kind == 3.0) {
                sort
            } else if b == 3 || b == 4 {
                (time * 4.0 + id * 0.7 + df).floor() % 2.0
            } else if b == 1 {
                0.0
            } else {
                (time * 1.5 + id * 0.3 + df * 0.4).floor() % 2.0
            };
            piece(c, k, x, gy, -12.0, -23.0, [(kind * 2.0 + frame) * 24.0, 2238.0 + b as f32 * 24.0, 24.0, 24.0]);
        }
    }
    //  ledges
    for l in &g.plats {
        let land = g.biome(l.x) as usize;
        let ly = fy0 + (10.0 - l.y) * cs + jy;
        //  one that slides: its rail, with a stop at each end
        if l.k == 1 {
            let rc = WHITE;
            let (ax, bx) = (fx0 + (l.a - cam) * cs, fx0 + (l.b - cam) * cs);
            c.line(ax, ly + 0.25 * cs, bx, ly + 0.25 * cs, 2.5 * u, rc.o(0.4));
            c.ellipse(ax, ly + 0.25 * cs, 0.08 * cs, rc.o(0.7));
            c.ellipse(bx, ly + 0.25 * cs, 0.08 * cs, rc.o(0.7));
        }
        //  the ledge: its two ends, and its middle laid end to end between them
        let r = at::LEDGE[land];
        let (mut x0, wide, mut top) = (wx(l.x), (l.w * TILE_PX).round().max(24.0), wy(l.y) - 8.0);
        //  one that crumbles: cracked, and a little darker. Stood on, it shakes, and bits drop from it; then it falls away, fading; and a
        //  while after it is there again
        let (mut seen, mut tint) = (1.0, [1.0; 3]);
        if l.k == 2 {
            use crate::game::{CRUMBLE_BACK, CRUMBLE_S};
            tint = [0.86, 0.8, 0.8];
            if l.t >= CRUMBLE_S {
                let f = l.t - CRUMBLE_S;
                if f < 0.6 {
                    top += (420.0 * f * f).round();
                    seen = 1.0 - f / 0.6;
                } else {
                    seen = ((l.t - (CRUMBLE_BACK - 0.4)) / 0.4).clamp(0.0, 1.0);
                }
            } else if l.t > 0.0 {
                x0 += (sd(time * 2900.0 + l.id as f32 * 50.0) * 1.4).round();
                top += (sd(time * 2300.0) * 0.8).round();
                for n in 0..4 {
                    let nf = n as f32;
                    let t = fract(time * 2.4 + nf * 0.27);
                    speck(c, k, x0 + 4.0 + (wide - 8.0) * rnd(l.id as f32 + nf * 3.0), top + 14.0 + 40.0 * t * t, 2.0, hex(0x2a2028).o(0.8 * (1.0 - t)));
                }
            }
        }
        if seen <= 0.0 {
            continue;
        }
        put(c, k, x0, top, sub(r, 0.0, 0.0, 12.0, r[3]), false, seen, tint);
        let mut at_x = 12.0;
        while at_x < wide - 12.0 {
            let part = (wide - 12.0 - at_x).min(112.0);
            put(c, k, x0 + at_x, top, sub(r, 12.0, 0.0, part, r[3]), false, seen, tint);
            at_x += part;
        }
        put(c, k, x0 + wide - 12.0, top, sub(r, 124.0, 0.0, 12.0, r[3]), false, seen, tint);
        if l.k == 2 {
            let mut cx = 4.0;
            let mut n = l.id as usize;
            while cx + 24.0 <= wide - 2.0 {
                put(c, k, x0 + cx, top + 5.0, at::H_CRACK[n % 2], false, seen, [1.0; 3]);
                cx += 26.0;
                n += 1;
            }
        }
    }
}

/// A piece of the sheet, its top left corner `dx`, `dy` of the view's pixels from (x, y) (which is put on a pixel first: pieces laid side by
/// side from the same place meet).
fn piece(c: &mut Canvas, k: &K, x: f32, y: f32, dx: f32, dy: f32, at: [f32; 4]) {
    let dot = k.cs / crate::scene::TILE_PX;
    let bx = k.fx0 + ((x - k.fx0) / dot).round() * dot;
    let by = k.fy0 + k.jy + ((y - k.fy0 - k.jy) / dot).round() * dot;
    sprite(c, k, bx + (dx + at[2] / 2.0) * dot, by + (dy + at[3] / 2.0) * dot, at, false);
}

/// What is in the way on the ground: pools of lava (beds of icicles over the ice), sprinklers, cushions, cactuses. Pictures of the sheet, all
/// of them (make_sprites.py's `pool`, `icicle`, `sprinkler`, `jet`, `cushion`, `arrows` and `cactus`).
fn hazards(c: &mut Canvas, s: &Scene, g: &Game, k: &K) {
    let K { cs, fx0, fy0, jy, time, cam, .. } = *k;
    let tile = crate::scene::TILE_PX;
    for z in &g.haz {
        let x = fx0 + (z.x - cam) * cs;
        let y = fy0 + (10.0 - z.y) * cs + jy;
        let id = z.id as f32;
        let b = z.b as usize;
        match z.k {
            1 if b == 1 => {
                //  over the ice: a bed of icicles standing up out of the snow, points up, and a glint on one of them that comes and goes
                let n = ((z.w * tile) / 10.0).floor().max(1.0);
                let left = ((z.w * tile - n * 10.0) / 2.0).round();
                let lit = if sd(time * 200.0 + id * 70.0) > 0.7 { (fract(id * 0.37) * n).floor() } else { -1.0 };
                for i in 0..n as usize {
                    let nf = i as f32;
                    let which = (rnd(nf * 3.0 + id) * 4.0).floor().min(3.0) + if nf == lit { 4.0 } else { 0.0 };
                    piece(c, k, x, y, left + nf * 10.0, -25.0, [which * 10.0, 2048.0, 10.0, 26.0]);
                }
            }
            1 => {
                //  a pool of lava, let into the ground: a dark scorched rim, the lava in it with a crust that drifts and bubbles that swell and
                //  burst, embers rising off it, and its light on the air above. As long as it is: its two ends, and its middle laid end to end.
                //  (in the city it is a vat of something lit, in the wasteland of something green)
                let hc = pk(b, [k.lavc, k.lavc, k.lavc, k.lavc, k.neon_a, hex(0xa6d63a)]);
                let hh = mix(hc, if b == 4 { WHITE } else { hex(0xfff2a0) }, 0.75);
                let w = z.w * cs;
                c.oval(x + w / 2.0, y, w * 0.62, w * 0.31, hc.o(0.13 + 0.05 * sd(time * 260.0 + id * 40.0)));
                let sy = 1976.0 + 24.0 * if b == 4 { 1.0 } else if b == 5 { 2.0 } else { 0.0 };
                let sx = 32.0 * ((time * 5.0 + id * 1.7).floor() % 4.0);
                let wide = (z.w * tile).round() + 6.0; // (its rim is outside it)
                piece(c, k, x, y, -3.0, -4.0, [sx, sy, 8.0, 24.0]);
                //  (each length of its middle a picture on from the last: its bubbles are not all of a size at once)
                let (mut at, mut n) = (8.0, 1.0);
                while at < wide - 8.0 {
                    let part = (wide - 8.0 - at).min(16.0);
                    piece(c, k, x, y, at - 3.0, -4.0, [(sx + 32.0 * n) % 128.0 + 8.0, sy, part, 24.0]);
                    at += part;
                    n += 1.0;
                }
                piece(c, k, x, y, wide - 11.0, -4.0, [sx + 24.0, sy, 8.0, 24.0]);
                for n in 0..5 {
                    let nf = n as f32;
                    let t = fract(time * (0.5 + 0.07 * nf) + nf * 0.23 + id * 0.13);
                    c.ellipse(x + (0.12 + 0.19 * nf) * w + 0.06 * cs * sd(time * 300.0 + nf * 80.0), y - 0.05 * cs - 0.85 * cs * t, (0.04 - 0.02 * t) * cs, mix(hh, hc, t).o(1.0 - t));
                }
            }
            2 => {
                //  a sprinkler: a jet of water straight up, on and off (the game's clock), with a spit of drops before it comes. The jet is its
                //  head, and under that lengths of it, one on another, down to the foot.
                let ph = md(g.clock + id * 0.37, 3.0);
                let lv = (ph / 0.15).clamp(0.0, 1.0) * ((1.3 - ph) / 0.15).clamp(0.0, 1.0);
                let h = (3.0 * tile * lv).round();
                let fr = (time * 10.0).floor() % 2.0;
                if h >= 3.0 {
                    piece(c, k, x, y, -12.0, -8.0 - h, [48.0 + fr * 24.0, 2074.0, 24.0, h.min(16.0)]);
                    let mut at = 16.0;
                    while at < h {
                        let part = (h - at).min(16.0);
                        piece(c, k, x, y, -8.0, -8.0 - h + at, [96.0 + fr * 16.0, 2074.0, 16.0, part]);
                        at += part;
                    }
                }
                if ph > 2.3 {
                    for d in 0..3 {
                        let t = fract(time * 3.0 + d as f32 * 0.33);
                        c.ellipse(x + (d as f32 - 1.0) * 0.1 * cs, y - 0.3 * cs - 0.3 * cs * t, 0.035 * cs, k.watc.o(1.0 - t));
                    }
                }
                piece(c, k, x, y, -12.0, -11.0, [if ph > 2.3 || lv > 0.01 { 24.0 } else { 0.0 }, 2074.0, 24.0, 12.0]);
            }
            3 => {
                //  a cushion: land on it and it throws her high (pressed under her, then sprung). Two arrows over it say so.
                let q = if g.bid == z.id { s.bng.x } else { 0.0 };
                let how = if q > 0.1 { 1.0 } else if q < -0.05 { 2.0 } else { 0.0 };
                piece(c, k, x, y, -24.0, -21.0, [how * 48.0, 2102.0, 48.0, 22.0]);
                piece(c, k, x, y, -7.0, -52.0, [150.0 + 14.0 * ((time * 3.0).floor() % 2.0), 2102.0, 14.0, 22.0]);
            }
            //  a cactus, in the desert (dead and grey, in the wasteland). Not to be landed on.
            4 => piece(c, k, x, y, -16.0, -55.0, [if z.b == 5 { 32.0 } else { 0.0 }, 2124.0, 32.0, 56.0]),
            //  what falls from above: a mark on the ground where it will land (it flashes, quicker as the thing comes), then the thing,
            //  with the air it tears through behind it; then, broken, bits of it thrown up, and dust
            5 if z.t >= 0.0 => {
                let col = hex(pk(b, [0x8a5a2c, 0xbfe6ff, 0xc98a52, 0x5a4048, 0xff2bd6, 0xe9dfc6]));
                let (px, gy) = (vx(k, z.x), vy(z.y));
                if z.broke == 0.0 {
                    let near = (z.t / crate::game::FALL_WARN).min(1.0);
                    let on = fract(z.t * (4.0 + 6.0 * near)) < 0.6;
                    let hot = if b == 1 { [0.6, 0.9, 1.0] } else { [1.0, 0.45, 0.35] };
                    putc(c, k, px, gy - 2.0, looped(&at::D_TARGET, z.t, 10.0), false, if on { 0.95 } else { 0.4 }, hot);
                    c.rect(scr(k, px - 1.0, 0.0).0, fy0 + jy, 2.0 * cs / tile, (gy - 4.0) * cs / tile, 0.0, WHITE.o(0.05 + 0.07 * near));
                    if z.fy < crate::game::FALL_FROM {
                        let fy = vy(z.fy);
                        for n in 1..5 {
                            let nf = n as f32;
                            c.rect(scr(k, px - 6.0 + nf * 2.0, 0.0).0, scr(k, 0.0, fy - 44.0 - nf * 9.0).1, 1.0 * cs / tile, 8.0 * cs / tile, 0.0, WHITE.o(0.35 - 0.06 * nf));
                        }
                        put(c, k, px - 13.0, fy - 44.0, at::H_FALL[b], false, 1.0, [1.0; 3]);
                    }
                } else {
                    let (age, fy) = (z.broke, vy(z.fy));
                    for n in 0..9 {
                        let nf = n as f32;
                        let (vx0, vy0) = ((rnd(id + nf * 7.0) - 0.5) * 150.0, -(60.0 + 110.0 * rnd(id * 3.0 + nf * 5.0)));
                        let (sx, sy) = (px + vx0 * age, fy - 8.0 + vy0 * age + 260.0 * age * age);
                        let size = 2.0 + (n % 3) as f32;
                        speck(c, k, sx, sy.min(gy - size), size, mix(col, if n % 2 == 0 { WHITE } else { hex(0x1a1422) }, 0.25).o(1.0 - age / 0.7));
                    }
                    if let Some(r) = once(&at::D_DUST, age, 0.45) {
                        putc(c, k, px, gy - 13.0, r, false, 0.85, [1.0; 3]);
                    }
                }
            }
            //  what leaps out of a pit: a blob of what the pit is full of, its point behind it, drips falling from it, and its light
            6 => {
                if let Some(ly) = Game::leap(g.clock, z.id, z.y) {
                    let sort = if b == 4 { 1 } else if b == 5 { 2 } else { 0 };
                    let hc = pk(sort, [k.lavc, k.neon_a, hex(0xa6d63a)]);
                    let down = Game::leap_falls(g.clock, z.id);
                    let (px, py) = (vx(k, z.x), vy(ly));
                    light(c, k, px, py - 17.0, 1, [0xff7a2a, 0x35e8ff, 0xa6d63a][sort], 0.5);
                    for n in 0..3 {
                        let nf = n as f32;
                        let t = fract(time * 2.2 + nf * 0.31 + id * 0.17);
                        speck(c, k, px - 5.0 + nf * 4.0, py + if down { -34.0 - 14.0 * t } else { 2.0 + 16.0 * t }, 2.0, hc.o(0.9 * (1.0 - t)));
                    }
                    let fr = ((time * 8.0 + id) as usize) % 2;
                    put(c, k, px - 13.0, py - 34.0, at::H_LEAP[sort * 4 + if down { 2 } else { 0 } + fr], false, 1.0, [1.0; 3]);
                }
            }
            _ => {}
        }
    }
}

/// Fish, bobbing, and the things to pick up, each in a bubble that breathes.
fn pickups(c: &mut Canvas, g: &Game, k: &K) {
    let K { cs, fx0, fy0, jy, time, cam, .. } = *k;
    for f in &g.fish {
        let id = f.id as f32;
        let (x, y) = (fx0 + (f.x - cam) * cs, fy0 + (10.0 - f.y) * cs + jy);
        //  the golden one's light, behind it
        if f.g {
            c.ellipse(x, y, 0.6 * cs, k.goldc.o(0.16 + 0.1 * sd(time * 300.0)));
        }
        //  It bobs, its tail going, and every so often turns right round as a coin does, one after another along a row: four pictures of the sheet
        //  (its tail up and down, three quarters on, edge on), turned round for the far half of the turn.
        let fy = y + 0.08 * cs * sd(time * 200.0 + id * 67.0);
        let turn = (fract(time / 2.4 - f.x * 0.11) / 0.32).min(1.0);
        let step = (turn * 8.0).floor() as usize % 8; // eighths of the turn
        let frame = match step {
            0 => if fract(time * 3.0 + id * 0.37) < 0.5 { 0.0 } else { 1.0 },
            2 | 6 => 3.0,
            4 => 0.0,
            _ => 2.0,
        };
        let flip = (3..=5).contains(&step); // its far side, half way round
        if g.who == 1 {
            //  (Akane's are not fish but flames, flickering: red, and the rare one blue)
            sprite(c, k, x, fy, at::A_FLAME[((time * 8.0 + id * 1.7) as usize) % 4 + if f.g { 4 } else { 0 }], false);
            continue;
        }
        sprite(c, k, x, fy, [frame * 34.0, 858.0 + if f.g { 22.0 } else { 0.0 }, 34.0, 22.0], flip);
    }
    //  (a picture of the sheet for each, make_sprites.py's `item`: what is in the bubble rocks)
    for it in &g.items {
        let id = it.id as f32;
        let x = fx0 + (it.x - cam) * cs;
        let y = fy0 + (10.0 - it.y) * cs + jy + 0.07 * cs * sd(time * 160.0 + id * 50.0);
        let step = (time * 2.5 + id * 0.37).floor() % 2.0;
        if it.k == 3 && g.who == 1 {
            //  (for Akane it is not a shark in the bubble but a red katana)
            sprite(c, k, x, y, at::A_ITEM[step as usize], false);
            continue;
        }
        if it.k == 1 && g.who == 1 {
            //  (nor catnip, but an oni's mask)
            sprite(c, k, x, y, at::A_MASK[step as usize], false);
            continue;
        }
        if it.k == 4 {
            //  (winged boots, for either of them: the wing at their heel flaps)
            sprite(c, k, x, y, at::I_BOOTS[((time * 5.0 + id * 0.37).floor() % 2.0) as usize], false);
            continue;
        }
        let row = match it.k { 2 => 1.0, 3 => 2.0, _ => 0.0 };
        sprite(c, k, x, y, [42.0 * step, 1850.0 + row * 42.0, 42.0, 42.0], false);
    }
}

/// The bubble she comes back in, out of a pit: round her, clear, a pale rim, a glint up and to the left and a smaller one low on the right;
/// it swells as it comes, wobbles as it floats, flickers as its time runs out, and bursts in a ring of drops.
fn bubble(c: &mut Canvas, g: &Game, k: &K) {
    let K { cs, fx0, fy0, jy, time, cam, .. } = *k;
    let p = &g.p;
    let dot = cs / crate::scene::TILE_PX;
    let (x, y) = (fx0 + (p.x - cam) * cs, fy0 + jy + (10.0 - p.y - 1.08) * cs);
    let (pale, blue) = (hex(0xd8f1ff), hex(0x7cc8ff));
    if p.bubble > 0.0 && g.state != OVER {
        let age = crate::game::BUBBLE_S - p.bubble;
        let grow = (age / 0.18).min(1.0);
        let r = 1.42 * cs * (0.6 + 0.4 * grow);
        let wob = 0.035 * sd(time * 300.0);
        let (rx, ry) = (r * (1.0 + wob), r * (1.0 - wob));
        if p.bubble > 0.4 || fract(time * 9.0) < 0.6 {
            c.ellipse(x, y, r * 0.98, blue.o(0.13));
            c.ring(x, y, rx, ry, 2.0 * dot, pale.o(0.9));
            c.ring(x, y, rx - 2.5 * dot, ry - 2.5 * dot, 1.5 * dot, blue.o(0.45));
            c.ellipse(x - rx * 0.5, y - ry * 0.52, 4.0 * dot, WHITE.o(0.9));
            c.ellipse(x - rx * 0.68, y - ry * 0.28, 2.0 * dot, WHITE.o(0.8));
            c.ellipse(x + rx * 0.5, y + ry * 0.55, 2.0 * dot, WHITE.o(0.5));
        }
    } else if p.burst < 0.3 {
        let e = p.burst / 0.3;
        let r = 1.42 * cs * (1.0 + 0.45 * e);
        c.ring(x, y, r, r, 2.0 * dot * (1.0 - e), pale.o(0.8 * (1.0 - e)));
        for n in 0..8 {
            let a = n as f32 * 45.0 + 20.0;
            speck(c, k, x + r * 1.05 * cd(a), y + r * 1.05 * sd(a) + 0.4 * cs * e * e, 3.0 - 1.5 * e, pale.o(1.0 - e));
        }
    }
}

/// A critter, dressed for the land it was born in. Over the ice: white and pale blue, snow on it. In the desert: the colour of sand, the
/// cucumber a cactus with spines. In the cave: burnt black, cracked, and lit from inside. In the city: dark, with neon on it. In the wasteland
/// they are their own bones. Each is pictures of the sheet (make_sprites.py's `bunny`, `vacuum` and `cucumber`): a row for the land, and across
/// it two of it going and one of it flat, landed on.
fn critter(c: &mut Canvas, g: &Game, k: &K, i: usize, e: &crate::game::Foe) {
    let K { cs, fx0, fy0, jy, time, cam, .. } = *k;
    let dot = cs / crate::scene::TILE_PX;
    let x = fx0 + (e.x - cam) * cs;
    let y = fy0 + (10.0 - e.y) * cs + jy;
    let land = e.land.min(5) as f32;
    let dead = e.dead.is_some();
    let step = if fract(time * 5.0 + i as f32 * 0.37) < 0.5 { 0.0 } else { 1.0 };
    //  (where its rows start in the sheet, how big a picture of it is, which one, and whether it is turned round)
    let (top, w, h, frame, flip): (f32, f32, f32, f32, bool) = match e.k {
        1 => {
            //  a dust bunny leaves motes of dust behind it
            if !dead {
                let bc = pk(e.land as usize, [k.bunc, hex(0xeef4fb), hex(0xc9a877), hex(0x3b2c2c), hex(0x3a2466), hex(0xe9dfc6)]);
                for m in 0..3 {
                    let mf = m as f32;
                    let t = fract(time * 1.3 + mf * 0.4);
                    c.ellipse(x - e.dir * (0.55 + 0.22 * mf + 0.1 * t) * cs, y - (0.1 + 0.16 * mf * t) * cs, (0.07 - 0.015 * mf) * cs, bc.o(0.5 * (1.0 - t)));
                }
            }
            (902.0, 44.0, 46.0, step, e.dir < 0.0)
        }
        2 => (1178.0, 50.0, 24.0, step, e.dir < 0.0),
        //  a cucumber hops on the spot (`dir` says how fast it is going, 0 to 1: it is long on its way up and down), its eyes on Peek
        3 => (1322.0, 36.0, 88.0, if e.dir > 0.45 { 1.0 } else { 0.0 }, g.p.x < e.x),
        //  a bat flaps, and has a shadow on the ground under it (the desert's and the wasteland's are vultures: bigger, and slower to flap)
        4 if matches!(e.land, 2 | 5) => (0.0, 60.0, 42.0, if fract(time * 3.5 + i as f32 * 0.37) < 0.5 { 0.0 } else { 1.0 }, false),
        4 => (0.0, 40.0, 30.0, if fract(time * 7.0 + i as f32 * 0.37) < 0.5 { 0.0 } else { 1.0 }, false),
        //  a llama chews, and draws its head back just before it spits, a bead swelling at its lips
        5 => (0.0, 74.0, 88.0, if Game::squirt(g.clock, e.id) > crate::game::SQUIRT_S - 0.4 { 2.0 } else if fract(time * 1.6 + i as f32 * 0.37) < 0.5 { 0.0 } else { 1.0 }, e.dir < 0.0),
        //  a burr rolls
        _ => (0.0, 38.0, 38.0, if fract((e.x * 1.7).abs()) < 0.5 { 0.0 } else { 1.0 }, false),
    };
    let frame = if !dead { frame } else if e.k == 5 { 3.0 } else { 2.0 };
    //  (its shadow on the ground under it: none over a pit)
    if !dead {
        if let Some(floor) = g.floor(e.x).filter(|f| *f <= e.y + 0.01) {
            shadow(c, k, e.x, floor, e.y - floor, w * 0.8);
        }
    }
    //  (the newer ones are among the world's pictures: where each is, is in atlas.rs)
    let rect = match e.k {
        4 => at::C_BAT[e.land.min(5) as usize * 3 + frame as usize],
        5 => at::C_LLAMA[e.land.min(5) as usize * 4 + frame as usize],
        6 => at::C_BURR[e.land.min(5) as usize * 3 + frame as usize],
        _ => [frame * w, top + land * h, w, h],
    };
    //  (a ward: a pale ring round it that turns, and a second inside it; her sword rings off it)
    if e.ward && !dead {
        let (cx, cy, r) = (x, y - h * 0.45 * dot, w.max(h) * 0.7 * dot);
        let pale = hex(0xcfe6ff);
        c.ring(cx, cy, r, r, 2.5 * dot, pale.o(0.85));
        c.ring(cx, cy, r * 0.84, r * 0.84, 1.0 * dot, pale.o(0.45));
        for m in 0..4 {
            let a = time * 2.2 + m as f32 * std::f32::consts::FRAC_PI_2 + i as f32;
            c.ellipse(cx + r * a.cos(), cy + r * a.sin(), 2.5 * dot, WHITE.o(0.95));
        }
    }
    //  (under Akane's blood moon they redden, the more the nearer it is, in a red light of their own)
    let blood = g.moon_at(e.x);
    if blood > 0.02 {
        if !dead {
            c.ellipse(x, y - h * 0.45 * dot, (w.max(h) * 0.62) * dot, hex(0xff2a3a).o(0.2 * blood));
        }
        let (sx, sy) = (rect[0], rect[1]);
        let left = fx0 + ((x - fx0) / dot - w / 2.0).round() * dot;
        let topy = fy0 + jy + ((y - (h / 2.0 - 1.0) * dot - fy0 - jy) / dot - h / 2.0).round() * dot;
        let (u0, u1) = if flip { (sx + w, sx) } else { (sx, sx + w) };
        c.image_tint(left, topy, w * dot, h * dot, [u0 / SHEET_W, sy / SHEET_H, u1 / SHEET_W, (sy + h) / SHEET_H], 1.0, [1.0, 1.0 - 0.45 * blood, 1.0 - 0.5 * blood]);
        return;
    }
    sprite(c, k, x, y - (h / 2.0 - 1.0) * dot, rect, flip);
}

/// What the llamas spit: drops in the air (the colour of the blanket on its back, which is the land's), and the splash where one came down.
fn drops(c: &mut Canvas, g: &Game, k: &K) {
    const WET: [u32; 6] = [0x5ab8f0, 0x9fe0ff, 0xf0c060, 0xff7a2a, 0x35e8ff, 0xa6d63a];
    let tint = |x: f32| {
        let h = hex(WET[g.biome(x).min(5) as usize]);
        [0.45 + 0.55 * h.r, 0.45 + 0.55 * h.g, 0.45 + 0.55 * h.b]
    };
    for d in &g.drops {
        //  (and two smaller behind it, where it has just been)
        for n in (0..3).rev() {
            let back = n as f32 * 0.035;
            let (x, y) = (vx(k, d.x - d.vx * back), vy(d.y - d.vy * back));
            if n == 0 {
                putc(c, k, x, y, at::H_DROP[0], false, 1.0, tint(d.x));
            } else {
                let h = hex(WET[g.biome(d.x).min(5) as usize]);
                speck(c, k, x - 1.0, y - 1.0, 3.0 - n as f32, h.o(0.7 - 0.2 * n as f32));
            }
        }
    }
    for s in &g.splashes {
        if let Some(r) = once(&[at::H_DROP[1], at::H_DROP[2], at::H_DROP[3]], s.age, 0.36) {
            putc(c, k, vx(k, s.x), vy(s.y) - 6.0, r, false, 1.0, tint(s.x));
        }
    }
}

/// Peek, as a pixel-art cat girl: one picture of her sheet (peek.png, drawn by make_sprites.py: five poses across, and down it her face as it is,
/// happy and hurt, then as a shark and as a shark biting, then the same five facing left). A tile and a half tall, standing on her feet, and blinking
/// while nothing can hurt her. Then, as a shark, her bite.
/// How many pictures there are of each of them (heroes.py's `ORDER`): she stands (4), blinks, runs (8), runs for joy (8), rises, hangs, falls (2),
/// is hurt, has won (2), bends down, swings (3), goes head over heels (8), flies (4), climbs, dives, and swings in the air (3).
const GIRL_N: usize = 49;

/// How much bigger she is than she was: she grows in two steps, not smoothly, so that her pixels stay pixels.
fn grown(s: &Scene) -> f32 {
    1.0 + 0.25 * (s.bg.x.clamp(0.0, 1.0) * 2.0).round()
}

/// Which of them it is now.
fn girl_frame(s: &Scene, g: &Game, time: f32) -> usize {
    let p = &g.p;
    let two = |fps: f32| (fract(time * fps) * 2.0) as usize;
    if g.airborne() && g.state != OVER {
        //  (in the air, at the dragon that flies)
        return if let Some(f) = swing_frame(g) {
            46 + f
        } else if p.hurt > 0.0 {
            25
        } else if p.vy > 3.0 {
            44
        } else if p.vy < -3.0 {
            45
        } else {
            40 + (fract(time * 1.6) * 4.0) as usize
        };
    }
    if g.state == OVER {
        25
    } else if g.state == VICTORY || g.state == WON {
        26 + if p.on { two(1.4) } else { 1 }
    } else if p.grab > 0.0 {
        if p.grab / GRAB_S > 0.35 { 28 } else { 0 }
    } else if p.spin > 0.0 {
        32 + (((1.0 - p.spin / crate::game::SPIN_S) * 8.0) as usize).min(7)
    } else if let Some(f) = swing_frame(g) {
        29 + f
    } else if g.bt() < 0.72 {
        30
    } else if p.hurt > 0.0 {
        25
    } else if !p.on {
        if p.vy > 5.0 { 21 } else if p.vy > -3.0 { 22 } else { 23 + two(5.0) }
    } else if p.vx.abs() > 0.6 {
        //  (a stride carries her a tile and three quarters, so her feet stay where they are put)
        (if s.joy.x > 0.2 { 13 } else { 5 }) + (p.step * 3.0).floor().rem_euclid(8.0) as usize
    } else if s.joy.x > 0.2 {
        26
    } else if fract(time * 0.3) < 0.04 {
        4
    } else {
        (fract(time * 0.8) * 4.0) as usize
    }
}

/// Where the hand is that holds what she holds, in the view's pixels from her feet (up is up).
fn her_hand(s: &Scene, g: &Game, time: f32, far: bool) -> (f32, f32) {
    let h = at::GIRL_HANDS[girl_frame(s, g, time) * 2 + far as usize];
    (h[0] * g.p.dir * grown(s), h[1] * grown(s))
}

fn peek(c: &mut Canvas, s: &Scene, g: &Game, k: &K) {
    let K { cs, fx0, fy0, jy, time, cam, .. } = *k;
    let p = &g.p;
    let big = grown(s);
    let ph = 1.5 * cs * big;
    //  (on the view's own pixels)
    let dotv = cs / crate::scene::TILE_PX;
    let px = fx0 + ((p.x - cam) * cs / dotv).round() * dotv;
    let fy = fy0 + jy + ((10.0 - p.y) * cs / dotv).round() * dotv + dotv;
    let (inv, over) = (p.inv > 0.0, g.state == OVER);
    //  with a star: a glow in all its colours behind her (it flickers as the star runs out), and sparks
    let sk = s.sk.x.clamp(0.0, 1.0);
    c.ellipse(px, fy - ph * 0.7, ph * 0.86, k.rain.o(0.34 * sk * if g.start() < 0.25 { 0.5 + 0.5 * sd(time * 1400.0) } else { 1.0 }));
    c.ellipse(px, fy - ph * 0.7, ph * 0.62, WHITE.o(0.3 * sk));
    let seen = if inv && g.state == PLAY && fract(time * 8.0) < 0.5 { 0.45 } else { 1.0 };
    //  her picture, whole, in whatever she is doing (assets/heroes.py): put down by her feet, turned round to face left
    let f = girl_frame(s, g, time);
    let i = f + GIRL_N * if g.who == 1 { 2 } else if p.shark > 0.0 { 1 } else { 0 };
    let dot = dotv * big;
    //  a bite: a shark bursts out of a splash ahead of her, opens wide, snaps shut, chews and dives back (assets/shark.py), one picture after
    //  another, in pixels as big as hers. `t` runs 0 to 1 through it; its jaws are shut on it by the end of what the bite reaches (game.rs).
    //  (behind her: her face is not to be hidden by it)
    let t = g.bt();
    if t < 0.999 {
        const ENDS: [f32; 11] = [0.05, 0.11, 0.18, 0.29, 0.38, 0.44, 0.54, 0.64, 0.76, 0.88, 1.0];
        let n = ENDS.iter().position(|e| t < *e).unwrap_or(10);
        let shudder = if (0.44..0.6).contains(&t) { if fract(time * 20.0) < 0.5 { 1.0 } else { -1.0 } } else { 0.0 };
        let (r, a) = (at::BITE[n], at::BITE_AT[n]);
        let (sx, sy) = (px + p.dir * (24.0 + shudder) * dot, fy - 38.0 * dot);
        let (x, u0, u1) = if p.dir < 0.0 { (sx - (r[2] - a[0]) * dot, r[0] + r[2], r[0]) } else { (sx - a[0] * dot, r[0], r[0] + r[2]) };
        c.image(x, sy - a[1] * dot, r[2] * dot, r[3] * dot, [u0 / SHEET_W, r[1] / SHEET_H, u1 / SHEET_W, (r[1] + r[3]) / SHEET_H], 1.0);
    }
    let (r, foot) = (at::GIRL[i], at::GIRL_FOOT[i]);
    let (x, u0, u1) = if p.dir < 0.0 { (px - (r[2] - foot[0]) * dot, r[0] + r[2], r[0]) } else { (px - foot[0] * dot, r[0], r[0] + r[2]) };
    c.image(x, fy - foot[1] * dot, r[2] * dot, r[3] * dot, [u0 / SHEET_W, r[1] / SHEET_H, u1 / SHEET_W, (r[1] + r[3]) / SHEET_H], seen);
    //  (winged boots: a little wing at each heel, beating fast in the air and slowly on the ground; they flicker as the boots run out)
    if p.wings > 0.0 && !over && p.spin <= 0.0 && (p.wings > 3.0 || fract(time * 5.0) < 0.6) {
        let up = fract(time * if p.on { 2.0 } else { 9.0 }) < 0.5;
        let r = at::I_WING[!up as usize];
        let (w, h) = (r[2] * dot, r[3] * dot);
        for heel in &at::GIRL_HEELS[f * 2..f * 2 + 2] {
            let x = px + p.dir * (heel[0] - 3.0) * dot;
            let (x, u0, u1) = if p.dir < 0.0 { (x, r[0] + r[2], r[0]) } else { (x - w, r[0], r[0] + r[2]) };
            c.image(x, fy - (heel[1] + 3.0) * dot - h / 2.0, w, h, [u0 / SHEET_W, r[1] / SHEET_H, u1 / SHEET_W, (r[1] + r[3]) / SHEET_H], seen);
        }
    }
}

/// Her shadow: on the ledge she stands on, else on the ground under her (none over a pit).
fn her_shadow(c: &mut Canvas, g: &Game, k: &K) {
    if g.state == OVER {
        return;
    }
    let p = &g.p;
    let under = if p.on { Some(p.y) } else { g.floor(p.x).filter(|f| *f <= p.y + 0.01) };
    if let Some(floor) = under {
        shadow(c, k, p.x, floor, p.y - floor, 26.0 * if p.big > 0.0 { 1.5 } else { 1.0 });
    }
}

/// Where a tile is across the view, and up it: its pixels.
fn vx(k: &K, t: f32) -> f32 {
    (t * TILE_PX).round() - (k.cam * TILE_PX).round()
}
fn vy(t: f32) -> f32 {
    ((10.0 - t) * TILE_PX).round()
}

/// A part of the dragon: its picture's corner at (x, y) of the view's pixels, cut off along `cut` (the ground, while it rises out of it).
fn dpart(c: &mut Canvas, k: &K, x: f32, y: f32, r: [f32; 4], cut: f32, alpha: f32, tint: [f32; 3]) {
    let h = r[3].min(cut - y);
    if h > 0.5 {
        put(c, k, x, y, sub(r, 0.0, 0.0, r[2], h.floor()), false, alpha, tint);
    }
}

/// Where a pixel of the view is in the window.
fn scr(k: &K, x: f32, y: f32) -> (f32, f32) {
    let dot = k.cs / TILE_PX;
    (k.fx0 + x * dot, k.fy0 + k.jy + y * dot)
}

/// A picture with its middle at (x, y) of the view's pixels.
fn putc(c: &mut Canvas, k: &K, x: f32, y: f32, r: [f32; 4], flip: bool, alpha: f32, tint: [f32; 3]) {
    put(c, k, (x - r[2] / 2.0).round(), (y - r[3] / 2.0).round(), r, flip, alpha, tint);
}

/// The same, turned `deg` degrees about its middle.
fn putt(c: &mut Canvas, k: &K, x: f32, y: f32, deg: f32, r: [f32; 4], alpha: f32, tint: [f32; 3]) {
    let (sx, sy) = scr(k, x, y);
    c.push_turn(sx, sy, deg);
    putc(c, k, x, y, r, false, alpha, tint);
    c.pop();
}

/// Which of a run of pictures it is `t` seconds in, `fps` of them a second, round and round.
fn looped<const N: usize>(a: &[[f32; 4]; N], t: f32, fps: f32) -> [f32; 4] {
    a[(t.max(0.0) * fps) as usize % N]
}

/// Which of a run of pictures that is gone through once, in `len` seconds, it is `age` seconds in (none before it starts or after it ends).
fn once<const N: usize>(a: &[[f32; 4]; N], age: f32, len: f32) -> Option<[f32; 4]> {
    (age >= 0.0 && age < len).then(|| a[((age / len * N as f32) as usize).min(N - 1)])
}

/// A soft light about (x, y) of the view's pixels: `size` 0 small, 1, 2 great.
fn light(c: &mut Canvas, k: &K, x: f32, y: f32, size: usize, col: u32, alpha: f32) {
    let h = hex(col);
    putc(c, k, x, y, at::D_HALO[size], false, alpha, [h.r, h.g, h.b]);
}

/// A square of the view's pixels, `size` of them a side.
fn speck(c: &mut Canvas, k: &K, x: f32, y: f32, size: f32, col: Col) {
    let (sx, sy) = scr(k, x.round(), y.round());
    let dot = k.cs / TILE_PX;
    c.rect(sx, sy, size * dot, size * dot, 0.0, col);
}

/// Fire's colours, dull red to pale yellow (as assets/dragon_fx.py has them).
const FIRE: [u32; 6] = [0x6a1408, 0xb8240a, 0xf04a0e, 0xff8a1c, 0xffc93c, 0xfff3b4];

/// Bits of bone thrown from about (x, y) of the view's pixels `age` seconds ago: `n` of them, each on its own way and turning, down to the
/// ground at `floor`, a hop, and gone. `power`: how hard they are thrown.
fn chunks(c: &mut Canvas, k: &K, (x, y): (f32, f32), (wide, tall): (f32, f32), floor: f32, age: f32, n: usize, seed: f32, power: f32) {
    const G: f32 = 900.0;
    if age < 0.0 || age > 3.0 {
        return;
    }
    for i in 0..n {
        let r = |j: f32| rnd(seed + i as f32 * 17.0 + j);
        let t = age - 0.25 * r(1.0);
        if t < 0.0 {
            continue;
        }
        let (x0, y0) = (x + (r(2.0) - 0.5) * wide, (y + (r(3.0) - 0.5) * tall).min(floor - 2.0));
        let (vx0, vy0, spin) = ((r(4.0) - 0.5) * 340.0 * power, -(130.0 + 250.0 * r(5.0)) * power, (r(6.0) - 0.5) * 1400.0);
        let tl = (-vy0 + (vy0 * vy0 + 2.0 * G * (floor - y0)).sqrt()) / G;
        let (px, py, turn) = if t <= tl {
            (x0 + vx0 * t, y0 + vy0 * t + 0.5 * G * t * t, spin * t)
        } else {
            //  a hop, a third as hard, and it lies where it comes down
            let t2 = t - tl;
            let vy1 = -0.32 * (vy0 + G * tl);
            let th = (-2.0 * vy1 / G).max(0.01);
            let tq = t2.min(th);
            (x0 + vx0 * tl + vx0 * 0.45 * tq, floor + vy1 * tq + 0.5 * G * tq * tq, spin * tl + spin * 0.4 * tq)
        };
        let a = 1.0 - ((t - tl - 0.7) / 0.5).clamp(0.0, 1.0);
        putt(c, k, px.round(), py.round(), turn, at::D_CHUNK[i % at::D_CHUNK.len()], a, [1.0; 3]);
    }
}

/// The Bone Dragon: one of the wasteland's giants, got up again, and mostly its head: a great skull that fills most of the view, resting on
/// its claw (assets/dragon_skull.py; make_dragon.py's OFFSET says where each part goes from where it stands).
///
/// It comes up out of the ground shaking, earth and bits of bone thrown up round it; the coal in its eye catches, and it roars. Then it
/// breathes: smoke out of its nose, fire streaming up off its eye. To spit it rears its skull up and drops its jaw (the dark of its
/// throat between them, and the teeth of its far side); for fire, a ball of it gathers in its mouth first. To slam it rears its whole head
/// and brings its chin down. A bone in the mouth knocks its head back, white. As it is hurt the fire in it shows: a glow in the holes of
/// its skull and its cracks lit from inside, then flames out of its nose. At the end it gapes and shakes, bursts of fire all over it, goes
/// slack, and its head breaks into pieces that fall, turning, and lie in a heap.
fn dragon(c: &mut Canvas, g: &Game, k: &K) {
    let Some(d) = &g.dragon else { return };
    if let Some(f) = &g.fly {
        //  (on the wing: only the ground breaking as it bursts out, and at the end the heap of it as the ground comes back)
        let (x, gy) = (vx(k, d.x), vy(2.0));
        if d.phase == 1 && d.t < 2.6 {
            for i in 0..7 {
                let a = ((d.t - 0.05 * i as f32) / 0.3).clamp(0.0, 1.0);
                let heave = if d.t < 1.6 { (sd(k.time * 1900.0 + i as f32 * 80.0) * 1.5).round() } else { 0.0 };
                put(c, k, x - 190.0 + 54.0 * i as f32, gy - 15.0 + heave, at::D_RUBBLE[i % 2], i % 3 == 0, a, EARTH);
            }
            chunks(c, k, (x - 30.0, gy - 6.0), (320.0, 6.0), gy - 4.0, d.t - 0.75, 18, 100.0, 1.5);
        }
        if d.phase == 3 && f.up < 1.0 {
            put(c, k, x - 190.0, gy - 121.0, at::D_PILE[0], false, 1.0, [1.0; 3]);
        }
        return;
    }
    let time = k.time;
    let (bx, gy) = (vx(k, d.x), vy(2.0));
    if bx < -300.0 || bx > VIEW.0 + 300.0 || d.phase == 0 {
        //  (under the ground: nothing to see, until it rises)
        return;
    }
    let dot = k.cs / TILE_PX;
    let pile = |c: &mut Canvas, a: f32| put(c, k, bx - 190.0, gy - 121.0, at::D_PILE[0], false, a, [1.0; 3]);
    if d.phase == 4 {
        pile(c, 1.0);
        //  (the last of its fire: smoke out of its eye and from under the heap)
        for (i, (x, y)) in [(bx - 78.0, gy - 62.0), (bx + 40.0, gy - 40.0)].into_iter().enumerate() {
            let age = fract(time * 0.42 + i as f32 * 0.55);
            if let Some(p) = once(&at::D_SMOKE, age, 1.0) {
                putc(c, k, x + 8.0 * age + (sd(time * 90.0 + i as f32 * 70.0) * 3.0).round(), y - 46.0 * age, p, false, 0.55 * (1.0 - age), [1.0; 3]);
            }
        }
        return;
    }
    let (rising, dying) = (d.phase == 1, d.phase == 3);
    let broke = dying && d.t >= BREAK_AT;
    //  how far out of the ground it is (a moment of the ground heaving first), and how hard it shakes (rising, and more and more at the end)
    let rise = if rising { ((d.t - 0.35) / 1.85).clamp(0.0, 1.0) } else { 1.0 };
    let rise = 1.0 - (1.0 - rise) * (1.0 - rise);
    let act = if d.phase == 2 { d.act } else { 0 };
    let shake = if rising && d.t < 2.2 || act == 4 && d.act_t < 1.1 { 2.0 } else if dying && !broke { 1.0 + 3.0 * d.t / BREAK_AT } else { 0.0 };
    let (jx, jy) = if shake > 0.0 { ((sd(time * 2900.0) * shake).round(), if dying { (sd(time * 2300.0 + 40.0) * shake * 0.5).round() } else { 0.0 }) } else { (0.0, 0.0) };
    //  (a bone in the mouth: its head is knocked back, and tips up)
    let knock = if d.phase == 2 { (1.0 - d.hurt / 0.3).clamp(0.0, 1.0).powi(2) } else { 0.0 };
    let (ox, oy) = (bx + jx + (9.0 * knock).round(), gy + ((1.0 - rise) * 340.0).round() + jy);
    let cut = if rising { gy + 4.0 } else { VIEW.1 };
    let flash = if d.phase == 2 {
        (1.0 - d.hurt / 0.16).clamp(0.0, 1.0)
    } else if dying && !broke && fract(d.t * (7.0 + 9.0 * d.t)) < 0.4 {
        0.75
    } else {
        0.0
    };
    let tint = if dying { [1.0 - 0.25 * (d.t / 3.0).min(1.0); 3] } else { [1.0; 3] };
    //  how angry it is: the fire in it shows more (and at the end, all of it)
    let anger = if dying { 2 } else { d.worn() as usize - 1 };
    //  how far open its mouth is: at the end it gapes, shaking, and then goes slack
    let open = if dying { (d.t / 0.3).min(1.0) * (1.0 - ((d.t - 1.05) / 0.4).clamp(0.0, 1.0)) * (0.92 + 0.08 * sd(time * 2100.0)) } else { d.mouth };
    //  (it breathes: its head rises and falls a pixel or two; slack, it sinks on its claw)
    let breathe = if d.phase == 2 { (sd(time * 110.0) * 2.0).round() } else if dying { (((d.t - 1.05) / 0.4).clamp(0.0, 1.0) * 12.0).round() } else { 0.0 };
    //  (spent, its breath gone: its chin sinks to the ground, and stays there to be hit; drawing that breath, its head goes up and back)
    let sink = if act == 6 { (d.act_t / 0.25).min(1.0) * ((crate::game::SPENT_S - d.act_t) / 0.25).clamp(0.0, 1.0) } else { 0.0 };
    let rear = if act == 5 { (d.act_t / 0.8).min(1.0) * ((crate::game::BREATH_IN - d.act_t) / 0.12).clamp(0.0, 1.0) } else { 0.0 };
    let breathe = breathe * (1.0 - sink) + (38.0 * sink).round();
    //  the skull's corner in the view, and the hinge of its jaw; how far the whole head is reared (to slam), and the skull and jaw apart
    let (sx0, sy0) = (ox + SKULL.0, oy + SKULL.1 - LIFT + breathe);
    let hinge = (sx0 + HINGE.0, sy0 + HINGE.1);
    let tilt = 16.0 * d.claw + 3.0 * knock + 7.0 * rear;
    let (up, down) = (tilt + 20.0 * open, tilt - 3.0 * open);
    //  a point of the skull's (or the jaw's) own space, where it is in the view with the head turned `deg` about the hinge
    let turned = |(px, py): (f32, f32), deg: f32| {
        let (s, co) = deg.to_radians().sin_cos();
        let (x, y) = (sx0 + px - hinge.0, sy0 + py - hinge.1);
        (hinge.0 + co * x - s * y, hinge.1 + s * x + co * y)
    };

    // ── broken: the heap comes, its claw drops, and the pieces of its head fall, turning, and lie where they land ──
    if broke {
        let t = d.t - BREAK_AT;
        pile(c, ((t - 0.5) / 0.8).clamp(0.0, 1.0));
        let (x, y) = (ox + SKULL.0 + CLAW_X, oy - CLAW_TOP);
        dpart(c, k, x + ELBOW.0 - at::D_ARM_AT[0][0], y + ELBOW.1 - at::D_ARM_AT[0][1] + (t * t * 700.0).round(), at::D_ARM[0], gy + 6.0, 1.0 - (t / 0.8).clamp(0.0, 1.0), tint);
        dpart(c, k, x, y + (t * t * 260.0).min(30.0).round(), at::D_CLAW[0], gy + 6.0, 1.0 - (t / 0.8).clamp(0.0, 1.0), tint);
        const G: f32 = 760.0;
        for (i, (r, a)) in at::D_SHARD.iter().zip(at::D_SHARD_AT).enumerate() {
            let rn = |j: f32| rnd(i as f32 * 23.0 + j);
            let tt = t - 0.24 * rn(3.0);
            let (cx, cy) = (sx0 + a[0] + r[2] / 2.0, sy0 + a[1] + r[3] / 2.0);
            //  (thrown outward from the middle of its head, and a little up)
            let (vx0, vy0, spin) = ((rn(1.0) - 0.5) * 90.0 + (cx - (sx0 + 235.0)) * 0.3, -30.0 - 150.0 * rn(2.0), (rn(4.0) - 0.5) * 220.0);
            let land = gy - r[3] * 0.25;
            let tl = (-vy0 + (vy0 * vy0 + 2.0 * G * (land - cy).max(0.0)).sqrt()) / G;
            let tq = tt.clamp(0.0, tl);
            let (x, y) = (cx + vx0 * tq, cy + vy0 * tq + 0.5 * G * tq * tq);
            putt(c, k, x.round(), y.round(), spin * tq, *r, 1.0 - ((tt - tl) / 0.5).clamp(0.0, 1.0), tint);
            if let Some(p) = once(&at::D_DUST, tt - tl, 0.5) {
                put(c, k, (x - 58.0).round(), gy - 28.0, p, false, 0.9, [1.0; 3]);
                put(c, k, (x - 2.0).round(), gy - 28.0, p, true, 0.9, [1.0; 3]);
            }
        }
        chunks(c, k, (sx0 + 235.0, sy0 + 170.0), (380.0, 150.0), gy - 4.0, t, 22, 300.0, 1.0);
        return;
    }

    // ── rising: the ground heaves and breaks where it comes up, and throws earth and bits of bone ──
    if rising {
        for i in 0..7 {
            let x = sx0 + 6.0 + 66.0 * i as f32;
            let a = ((d.t - 0.06 * i as f32) / 0.3).clamp(0.0, 1.0) * (1.0 - ((d.t - 2.0) / 0.6).clamp(0.0, 1.0));
            let heave = if d.t < 2.2 { (sd(time * 1900.0 + i as f32 * 80.0) * 1.5).round() } else { 0.0 };
            put(c, k, x, gy - 15.0 + heave, at::D_RUBBLE[i % 2], i % 3 == 0, a, EARTH);
        }
    }
    //  its claw, on the ground under its jaw, holding its head up (behind the jaw): lifted about its elbow as its head rears to slam, and
    //  down hard with it; a shadow on the ground under it
    if d.phase >= 2 || rise > 0.95 {
        let (gx, gyy) = scr(k, ox + SKULL.0 + CLAW_X + 110.0, gy);
        c.oval(gx, gyy, 120.0 * dot, 5.0 * dot, hex(0x1a1010).o(0.28 * (1.0 - d.claw)));
    }
    {
        let (x, y) = (ox + SKULL.0 + CLAW_X, oy - CLAW_TOP);
        //  (its upper arm first, behind everything: the elbow the forearm turns about, and the bone up from it to its shoulder)
        dpart(c, k, x + ELBOW.0 - at::D_ARM_AT[0][0], y + ELBOW.1 - at::D_ARM_AT[0][1], at::D_ARM[0], cut, 1.0, tint);
        let (ex, ey) = scr(k, x + ELBOW.0, y + ELBOW.1);
        c.push_turn(ex, ey, 22.0 * d.claw);
        dpart(c, k, x, y, at::D_CLAW[0], cut, 1.0, tint);
        if flash > 0.0 {
            dpart(c, k, x, y, at::D_CLAW[1], cut, flash, [1.0; 3]);
        }
        c.pop();
    }
    let (hx, hy) = scr(k, hinge.0, hinge.1);
    //  where its fire comes from: the middle of its open mouth
    let mouth = {
        let (a, b) = (turned(MOUTH_AT, up), turned((MOUTH_AT.0, MOUTH_AT.1 + 8.0), down));
        ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
    };
    //  the dark of its throat, between its jaws (never more of it than they are apart); and deep in it, once it is angry, fire
    let throat = (open * 4.0).floor() as usize;
    if throat >= 1 {
        let (r, a) = (at::D_GULLET[throat.min(4) - 1], at::D_GULLET_AT[throat.min(4) - 1]);
        c.push_turn(hx, hy, tilt);
        dpart(c, k, sx0 + a[0], sy0 + a[1], r, cut, 1.0, [1.0; 3]);
        c.pop();
        if anger >= 1 {
            let (fx, fy) = turned((306.0, 240.0), (up + down) / 2.0);
            light(c, k, fx, fy - 6.0, 1, FIRE[2], 0.5);
            putc(c, k, fx, fy - 14.0, looped(&at::D_FLAME, time + 0.3, 12.0), false, 1.0, [1.0; 3]);
            if anger >= 2 {
                putc(c, k, fx - 30.0, fy - 8.0, looped(&at::D_FLAME_S, time, 13.0), true, 1.0, [1.0; 3]);
            }
        }
    }
    //  its fire, before and while it spits fireballs: a ball of it gathers in its mouth, behind its teeth, and lights them
    if d.charge > 0.0 {
        let f = d.charge * (0.85 + 0.15 * sd(time * 2200.0));
        light(c, k, mouth.0, mouth.1, 2, FIRE[2], 0.55 * f);
        let r = if d.charge < 0.5 { looped(&at::D_ORB_S, time, 14.0) } else { looped(&at::D_ORB, time, 14.0) };
        putc(c, k, mouth.0, mouth.1, r, false, 1.0, [1.0; 3]);
        //  (sparks drawn in to it)
        for i in 0..8 {
            let ph = fract(time * 2.2 + i as f32 * 0.37);
            let a = i as f32 * 47.0 + 20.0;
            let far = 46.0 * (1.0 - ph);
            speck(c, k, mouth.0 + cd(a) * far, mouth.1 + sd(a) * far * 0.7, if ph > 0.6 { 2.0 } else { 1.0 }, hex(FIRE[4]).o(d.charge * ph));
        }
    }
    //  its jaw, and its skull over it (white, when it is hit); and on the skull the fire in it, once it is angry: it comes and goes
    for (deg, y, r, white) in [(down, JAW_TOP, at::D_JAW[0], at::D_JAW[1]), (up, 0.0, at::D_SKULL[0], at::D_SKULL[1])] {
        c.push_turn(hx, hy, deg);
        dpart(c, k, sx0, sy0 + y, r, cut, 1.0, tint);
        if y == 0.0 && anger >= 1 && !rising {
            let (r, a) = (at::D_HOT[anger - 1], at::D_HOT_AT[anger - 1]);
            let pulse = 0.72 + 0.28 * sd(time * 330.0) * if dying { sd(time * 1700.0) } else { 1.0 };
            dpart(c, k, sx0 + a[0], sy0 + a[1], r, cut, pulse * if dying { 1.0 - ((d.t - 1.05) / 0.45).clamp(0.0, 1.0) * 0.7 } else { 1.0 }, [1.0; 3]);
        }
        if flash > 0.0 {
            dpart(c, k, sx0, sy0 + y, white, cut, flash, [1.0; 3]);
        }
        c.pop();
    }
    //  its eye: a coal in the socket with a slit down it, fire streaming up off it. It catches as its head comes out of the ground (a
    //  burst), burns high when it roars, gathers fire or is angry, and gutters as it dies
    let (ex, ey) = turned(EYE, up);
    let lit_at = 1.25;
    if (!rising || d.t >= lit_at) && ey < cut {
        let flicker = 0.9 + 0.1 * sd(time * 1700.0) * sd(time * 610.0);
        let dim = if dying { 1.0 - ((d.t - 1.0) / 0.5).clamp(0.0, 1.0) * 0.75 } else { 1.0 - 0.75 * sink };
        let high = (rising || open > 0.3 || d.charge > 0.2 || anger >= 2) && dim > 0.6;
        light(c, k, ex, ey - 4.0, if high { 2 } else { 1 }, FIRE[2], (if high { 0.5 } else { 0.42 }) * flicker * dim);
        if dim > 0.3 || fract(time * 9.0) < 0.5 {
            let (r, a) = if high { (looped(&at::D_EYE_BIG, time, 12.0), at::D_EYE_AT[1]) } else { (looped(&at::D_EYE, time, 11.0), at::D_EYE_AT[0]) };
            dpart(c, k, (ex - a[0]).round(), (ey - a[1]).round(), r, cut, 1.0, [1.0; 3]);
        }
        if rising {
            if let Some(p) = once(&at::D_BOOM_S, d.t - lit_at, 0.35) {
                putc(c, k, ex, ey, p, false, 1.0, [1.0; 3]);
            }
        }
        //  (sparks up off it, more the angrier it is)
        for i in 0..(3 + 4 * anger) {
            let ph = fract(time * (0.55 + 0.07 * i as f32) + i as f32 * 0.37);
            let x = ex + 5.0 + ph * (16.0 + 3.0 * i as f32) + sd(time * 200.0 + i as f32 * 90.0) * 3.0;
            speck(c, k, x, ey - 10.0 - ph * (60.0 + 6.0 * i as f32), if ph < 0.35 { 2.0 } else { 1.0 }, mix(hex(FIRE[4]), hex(FIRE[1]), ph).o((1.0 - ph) * dim));
        }
    }
    //  its nose: a puff of smoke with each breath; and when it is at its angriest, a flame
    let (nx, ny) = turned(NOSTRIL, up);
    if d.phase == 2 && ny < cut {
        if anger >= 2 {
            light(c, k, nx, ny - 4.0, 0, FIRE[2], 0.6);
            let r = looped(&at::D_FLAME_S, time + 0.5, 12.0);
            put(c, k, (nx - r[2] / 2.0).round(), (ny + 3.0 - r[3]).round(), r, false, 1.0, [1.0; 3]);
        }
        let age = fract(time * 110.0 / 360.0 + 0.3) * 3.27;
        if let Some(p) = once(&at::D_SMOKE, age, 0.9) {
            putc(c, k, nx - 6.0 - 16.0 * age, ny - 6.0 - 22.0 * age, p, false, 0.7 * (1.0 - age / 0.9), [1.0; 3]);
        }
    }
    //  rising: bits thrown up as it breaks the ground, and again as its eye catches; its roar, rings going out from its mouth
    if rising {
        chunks(c, k, (sx0 + 200.0, gy - 6.0), (400.0, 6.0), gy - 4.0, d.t - 0.3, 9, 100.0, 1.15);
        chunks(c, k, (sx0 + 200.0, gy - 6.0), (400.0, 6.0), gy - 4.0, d.t - 1.1, 6, 200.0, 0.9);
        let (mx, my) = scr(k, mouth.0, mouth.1);
        for i in 0..3 {
            let a = (d.t - 1.62 - 0.16 * i as f32) / 0.7;
            if a > 0.0 && a < 1.0 {
                let r = (24.0 + 250.0 * a) * dot;
                c.ring(mx, my, r, r * 0.8, (4.0 - 3.0 * a) * dot, hex(0xf8ecd2).o(0.55 * (1.0 - a)));
            }
        }
    }
    //  (and the roar that shakes bones down out of the sky)
    if act == 4 {
        let (mx, my) = scr(k, mouth.0, mouth.1);
        for i in 0..3 {
            let a = (d.act_t - 0.2 - 0.18 * i as f32) / 0.7;
            if a > 0.0 && a < 1.0 {
                let r = (24.0 + 250.0 * a) * dot;
                c.ring(mx, my, r, r * 0.8, (4.0 - 3.0 * a) * dot, hex(0xf8ecd2).o(0.55 * (1.0 - a)));
            }
        }
    }
    //  dying: bursts of fire all over its head, one after another, quicker and quicker
    if dying {
        let n = (d.t / 0.13).floor();
        for j in 0..4 {
            let i = n - j as f32;
            if i < 0.0 {
                continue;
            }
            let at_ = turned((40.0 + 390.0 * rnd(i * 7.0 + 1.0), 80.0 + 160.0 * rnd(i * 13.0 + 5.0)), up);
            if let Some(p) = once(&at::D_BOOM, d.t - i * 0.13, 0.5) {
                putc(c, k, at_.0, at_.1, p, (i as i32) % 2 == 0, 1.0, [1.0; 3]);
            }
        }
    }
}

/// What the earth thrown up is coloured (its picture is bone).
const EARTH: [f32; 3] = [0.66, 0.56, 0.46];
/// When, into its end, its head breaks up.
const BREAK_AT: f32 = 1.5;
/// Where the dragon's head is, as assets/dragon_skull.py and make_dragon.py draw it: the skull's corner from where the dragon stands, the
/// hinge of its jaw, the top of the jaw's picture, the middle of its eye socket, of its mouth and of its nostril (all in the skull's own
/// space).
const SKULL: (f32, f32) = (-255.0, -308.0);
const HINGE: (f32, f32) = (384.0, 240.0);
const JAW_TOP: f32 = 196.0;
const EYE: (f32, f32) = (306.0, 166.0);
const MOUTH_AT: (f32, f32) = (150.0, 236.0);
const NOSTRIL: (f32, f32) = (46.0, 196.0);
/// How far its head is held up off the ground on its claw; and the claw's picture: its top over the ground, and the elbow it turns about
/// (in its own picture).
const LIFT: f32 = 58.0;
const CLAW_TOP: f32 = 96.0;
/// (tucked under the back of its head, from the left edge of the skull's picture)
const CLAW_X: f32 = 172.0;
const ELBOW: (f32, f32) = (280.0, 0.0);

/// Its breath: as it draws it the ground glows, in warning; then fire, out of its mouth and along the ground, as far as it glowed (its far end it does not reach).
fn breath(c: &mut Canvas, g: &Game, k: &K) {
    let Some(d) = g.dragon.as_ref().filter(|d| d.phase == 2 && d.act == 5) else { return };
    let (gy, time, dot) = (vy(2.0), k.time, k.cs / TILE_PX);
    let wall = vx(k, d.x - crate::game::WALL + 1.0);
    let short = vx(k, d.x - 14.0 + crate::game::FIRE_SHORT);
    let t = d.act_t - crate::game::BREATH_IN;
    if t < 0.0 {
        let warn = (d.act_t / crate::game::BREATH_IN).powi(2);
        let on = if fract(d.act_t * (3.0 + 5.0 * warn)) < 0.55 { 1.0 } else { 0.45 };
        let (x, y) = scr(k, short, gy - 34.0);
        let stops = [(0.0, hex(FIRE[2]).o(0.0)), (1.0, hex(FIRE[2]).o(0.6 * warn * on))];
        c.rect(x, y, (wall - short).max(0.0) * dot, 34.0 * dot, 0.0, Paint::Linear([x, y], [x, y + 34.0 * dot], &stops));
        //  (and where it ends, a line of embers standing up)
        for i in 0..6 {
            let ph = fract(time * 1.6 + i as f32 * 0.17);
            speck(c, k, short + (i % 2) as f32 * 2.0, gy - 44.0 * ph, 2.0, hex(FIRE[4]).o(warn.sqrt() * (1.0 - ph)));
        }
        return;
    }
    let (from, end) = (wall - t * 26.0 * TILE_PX, crate::game::BREATH_S);
    let die = ((end - t) / 0.25).clamp(0.0, 1.0);
    if die <= 0.0 {
        return;
    }
    //  along the ground: a wall of flames, two deep, running away from it (they die down together at the end)
    let left = from.max(short + 8.0);
    let sunk = ((1.0 - die) * 30.0).round();
    for (row, step, back) in [(0, 15.0, 9.0), (1, 17.0, 0.0)] {
        let mut i = 0;
        let mut x = wall - 8.0 - back;
        while x > left {
            let f = (i * 2 + row) as f32;
            let r = looped(&at::D_FLAME, time + f * 0.173, 12.0 + (i % 3) as f32);
            //  (some taller than others, and each up and down; the foot of it cut off at the ground)
            let low = (4.0 + 9.0 * rnd(f + 3.0) + 3.0 * sd(time * 500.0 + f * 77.0)).round() - 9.0 * (1 - row) as f32 + sunk;
            let cut = low.max(0.0).min(r[3] - 1.0);
            put(c, k, (x - r[2] / 2.0).round(), (gy + 2.0 - r[3] + low).round(), sub(r, 0.0, 0.0, r[2], r[3] - cut), i % 2 == 0, 1.0, if row == 0 { [0.78, 0.62, 0.62] } else { [1.0; 3] });
            let ph = fract(time * 1.8 + f * 0.37);
            speck(c, k, x - 26.0 * ph, gy - 40.0 - 40.0 * ph, 2.0, hex(FIRE[4]).o(1.0 - ph));
            x -= step;
            i += 1;
        }
    }
    //  the jet, down out of its mouth to the ground: balls of fire, small at its teeth, breaking open as they come down
    let (mx, my) = (vx(k, d.x) + SKULL.0 + MOUTH_AT.0, gy + SKULL.1 - LIFT + MOUTH_AT.1 + 8.0);
    if die > 0.5 {
        light(c, k, mx - 40.0, (my + gy) / 2.0, 2, FIRE[2], 0.6);
        for n in 0..13 {
            let q = fract(n as f32 / 13.0 + time * 2.4);
            let wob = sd(time * 900.0 + n as f32 * 97.0) * 7.0 * q;
            let (x, y) = (mx - 104.0 * q + wob, my + (gy - 22.0 - my) * (0.45 * q + 0.55 * q * q));
            let r = if q < 0.3 { looped(&at::D_ORB_S, time + n as f32 * 0.11, 14.0) } else if q < 0.62 { looped(&at::D_ORB, time + n as f32 * 0.11, 14.0) } else { at::D_BOOM[2 + ((q - 0.62) / 0.38 * 3.0) as usize] };
            putc(c, k, x.round(), y.round(), r, n % 2 == 0, 1.0, [1.0; 3]);
        }
    }
    let (sx, sy) = scr(k, 0.0, 0.0);
    c.rect(sx, sy, VIEW.0 * dot, VIEW.1 * dot, 0.0, hex(FIRE[2]).o(0.1 * die));
}

/// The lava its fireballs leave: a burst of fire and a crown of drops as each comes down, then a pool let into the ground, the lava in it
/// drifting and bubbling, flames standing on it and sparks going up, its light on the air over it; and at the end it crusts over, black,
/// and is gone.
fn lava(c: &mut Canvas, g: &Game, k: &K) {
    let gy = vy(2.0);
    for (n, p) in g.pools.iter().enumerate() {
        let x = vx(k, p.x);
        let left = p.life - p.t;
        let seed = (p.x * 7.0).floor();
        //  the pool: growing, hot, or going cold
        let r = if p.t < 0.06 {
            at::D_POOL_GROW[0]
        } else if p.t < 0.13 {
            at::D_POOL_GROW[1]
        } else if left < 0.5 {
            at::D_POOL_COLD[(((0.5 - left) / 0.5 * 3.0) as usize).min(2)]
        } else {
            looped(&at::D_POOL, k.time + seed * 0.13, 9.0)
        };
        let hot = (left / 0.5).clamp(0.0, 1.0) * (p.t / 0.15).min(1.0);
        light(c, k, x, gy - 6.0, 1, FIRE[2], 0.4 * hot * (0.85 + 0.15 * sd(k.time * 900.0 + seed * 50.0)));
        put(c, k, (x - r[2] / 2.0).round(), gy - 6.0, r, false, (left / 0.12).clamp(0.0, 1.0), [1.0; 3]);
        if hot > 0.5 {
            //  flames standing on it, each in its own time (the middle one tall); they die down just before it goes cold
            for (i, (dx, big)) in [(-14.0, false), (0.0, true), (13.0, false), (-5.0, false)].into_iter().enumerate() {
                let t = k.time + seed * 0.21 + i as f32 * 0.37;
                let r = if big { looped(&at::D_FLAME, t, 12.0) } else { looped(&at::D_FLAME_S, t, 13.0) };
                put(c, k, (x + dx - r[2] / 2.0).round(), gy + 4.0 - r[3], r, (i + n) % 2 == 1, 1.0, [1.0; 3]);
            }
        }
        //  sparks going up off it
        for i in 0..5 {
            let ph = fract(k.time * (0.7 + 0.11 * i as f32) + seed * 0.31 + i as f32 * 0.23);
            let sx = x + (rnd(seed + i as f32 * 3.0) - 0.5) * 34.0 + sd(k.time * 240.0 + i as f32 * 80.0) * 2.5;
            speck(c, k, sx, gy - 4.0 - 52.0 * ph, if ph < 0.3 { 2.0 } else { 1.0 }, mix(hex(FIRE[4]), hex(FIRE[1]), ph).o((1.0 - ph) * hot));
        }
        //  as it goes cold: smoke off it
        if let Some(r) = once(&at::D_SMOKE, 0.6 - left, 0.6) {
            putc(c, k, x + 4.0, gy - 10.0 - 22.0 * (0.6 - left), r, false, 0.7, [1.0; 3]);
        }
        //  the splash as the fireball comes down
        if let Some(r) = once(&at::D_SPLASH, p.t, 0.42) {
            put(c, k, (x - r[2] / 2.0).round(), gy + 4.0 - r[3], r, n % 2 == 1, 1.0, [1.0; 3]);
        }
    }
}

/// What the dragon throws. Bones, turning as they fly (a shadow under each on the ground) and rolling. A bone she hit, going back, hot
/// and gold, a streak of itself behind it. Fireballs, each with its tail of flame and the smoke it leaves, a flash at its mouth as it is
/// spat, and a ring of light closing on the ground where it will come down. And its slam's spikes: they burst out of the ground one
/// cluster after another along the way, each up as the wave reaches it and sinking back behind.
fn shots(c: &mut Canvas, g: &Game, k: &K) {
    let gy = vy(2.0);
    let dot = k.cs / TILE_PX;
    let maw = g.maw();
    for s in &g.shots {
        let (x, y) = (vx(k, s.x), vy(s.y));
        match s.k {
            6 | 7 => {}
            5 => {
                //  where it will come down: a ring of light on the ground, closing as it comes
                let fall = s.y - 2.0;
                let tl = (s.vy + (s.vy * s.vy + 2.0 * SHOT_G * fall.max(0.0)).sqrt()) / SHOT_G;
                let lx = vx(k, s.x + s.vx * tl);
                let near = (1.0 - tl / 0.9).clamp(0.0, 1.0);
                let pulse = 0.75 + 0.25 * sd(k.time * 1500.0);
                light(c, k, lx, gy, 1, FIRE[2], (0.25 + 0.3 * near) * pulse);
                putc(c, k, lx, gy + 1.0, at::D_TARGET[((near * 4.0) as usize).min(3)], false, 0.55 + 0.45 * near, [1.0; 3]);
                //  the flash at its mouth as it is spat (where it was, that long ago)
                if let Some(p) = once(&at::D_BOOM_S, s.age, 0.3) {
                    let (x0, y0) = (s.x - s.vx * s.age, s.y - s.vy * s.age - 0.5 * SHOT_G * s.age * s.age);
                    putc(c, k, vx(k, x0), vy(y0), p, false, 1.0, [1.0; 3]);
                }
                //  the smoke it leaves along its way: where it was a moment ago, and a moment before that
                for i in (1..6).rev() {
                    let back = 0.075 * i as f32;
                    if back < s.age - 0.05 {
                        let (bx, by) = (s.x - s.vx * back, s.y - s.vy * back - 0.5 * SHOT_G * back * back);
                        putc(c, k, vx(k, bx), vy(by), at::D_SMOKE[i], (i % 2) == 0, 0.75 - 0.1 * i as f32, [1.0; 3]);
                    }
                }
                //  the ball itself, its head first along its way
                light(c, k, x, y, 1, FIRE[3], 0.5);
                let deg = (-s.vy).atan2(s.vx).to_degrees() - 180.0;
                let r = looped(&at::D_FIREBALL, k.time + s.x, 14.0);
                let (sx, sy) = scr(k, x, y);
                c.push_turn(sx, sy, deg);
                put(c, k, x - 14.0, y - 18.0, r, false, 1.0, [1.0; 3]);
                c.pop();
            }
            3 => {
                //  clusters of spikes every three quarters of a tile from where its chin came down: each bursts up as the wave gets to it,
                //  stands a moment, and sinks back (earth thrown up round its foot while it is out)
                const STEP: f32 = 0.75;
                let from = g.dragon.as_ref().map_or(s.x, |d| d.x - crate::game::WALL - 0.3);
                let mut i = ((from - s.x - 1.5) / STEP).floor().max(0.0);
                while from - i * STEP > s.x - 0.4 {
                    let st = from - i * STEP;
                    let behind = st - s.x;
                    let up = ((behind + 0.4) / 0.4).clamp(0.0, 1.0) * (1.0 - ((behind - 0.55) / 0.85).clamp(0.0, 1.0));
                    i += 1.0;
                    if up <= 0.0 {
                        continue;
                    }
                    let v = (i as usize) % 2;
                    let (px, top) = (vx(k, st) - 40.0, gy + 2.0 - (96.0 * (1.0 - (1.0 - up) * (1.0 - up))).round());
                    let r = at::D_SPIKES[v];
                    let h = r[3].min(gy + 2.0 - top).floor();
                    if h > 0.5 {
                        put(c, k, px, top, sub(r, 0.0, 0.0, r[2], h), false, 1.0, [1.0; 3]);
                    }
                    put(c, k, px + 8.0, gy - 14.0, at::D_RUBBLE[v], v == 1, up.min(0.5) * 2.0, EARTH);
                    if let Some(p) = once(&at::D_DUST, behind / 1.4, 1.0) {
                        put(c, k, px - 30.0, gy - 28.0, p, false, 0.8, [1.0; 3]);
                    }
                }
            }
            _ => {
                if s.k == 1 {
                    let h = ((y - gy).abs() / 200.0).min(1.0);
                    let (sx, sy) = scr(k, x, gy);
                    c.oval(sx, sy, (0.5 - 0.2 * h) * k.cs, (0.13 - 0.05 * h) * k.cs, BLACK.o(0.3 - 0.15 * h));
                }
                if s.k == 9 {
                    //  (in the air: a pale light round it, that says it is one to hit)
                    light(c, k, x, y, 1, 0xd8ecff, 0.5 + 0.15 * sd(k.time * 700.0));
                }
                let i = ((s.turn.rem_euclid(360.0) / 22.5).round() as usize) % 16;
                if s.k == 4 {
                    //  hit back: hot and gold, and where it has just been, fainter and fainter
                    let (tx, ty) = maw.map_or((x + 1.0, y), |(mx, my)| (vx(k, mx), vy(my)));
                    let n = (tx - x).hypot(ty - y).max(1.0);
                    let (ux, uy) = ((tx - x) / n, (ty - y) / n);
                    light(c, k, x, y, 1, 0xffe07a, 0.8);
                    for j in (1..3).rev() {
                        let back = 14.0 * j as f32;
                        let turn = s.turn - 30.0 * j as f32;
                        let bi = ((turn.rem_euclid(360.0) / 22.5).round() as usize) % 16;
                        putc(c, k, x - ux * back, y - uy * back, at::D_BONE[bi], false, 0.55 - 0.2 * j as f32, [1.0, 0.9, 0.5]);
                    }
                    putc(c, k, x, y, at::D_BONE[i], false, 1.0, [1.0, 0.95, 0.62]);
                } else {
                    putc(c, k, x, y, at::D_BONE[i], false, 1.0, [1.0; 3]);
                    //  (one rolling: dust kicked up behind it)
                    if s.k == 2 {
                        let ph = fract(k.time * 5.0 + s.x);
                        speck(c, k, x + 12.0 + 10.0 * ph, gy - 2.0 - 7.0 * ph, 2.0, hex(0xd8c8a4).o(0.8 * (1.0 - ph)));
                        speck(c, k, x + 16.0 + 14.0 * fract(ph + 0.5), gy - 1.0 - 5.0 * fract(ph + 0.5), 1.0, hex(0xb8a682).o(0.8 * (1.0 - fract(ph + 0.5))));
                    }
                }
            }
        }
    }
    let _ = dot;
}

/// The dragon's blows, over everything: a crack of light where a bone is hit back (or breaks on her); a burst of fire, and bits knocked
/// off, where one goes into its mouth; dust rolling away each side of where its chin comes down; and a white flash as its head breaks up.
fn blows(c: &mut Canvas, s: &Scene, g: &Game, k: &K) {
    let (hx, hy) = (vx(k, g.hx), vy(g.hy));
    let gy = vy(2.0);
    if let Some(p) = once(&at::D_HIT, s.time - s.t_crack, 0.24) {
        if s.t_crack >= 0.0 {
            putc(c, k, hx, hy, p, false, 1.0, [1.0; 3]);
        }
    }
    if s.t_dhit >= 0.0 {
        let (hx, hy) = (vx(k, g.dhx), vy(g.dhy));
        let age = s.time - s.t_dhit;
        if let Some(p) = once(&at::D_BOOM, age, 0.5) {
            light(c, k, hx, hy, 2, FIRE[3], 0.6 * (1.0 - age / 0.5));
            putc(c, k, hx, hy, p, false, 1.0, [1.0; 3]);
        }
        chunks(c, k, (hx + 10.0, hy), (50.0, 30.0), if g.fly.is_some() { VIEW.1 + 60.0 } else { gy - 4.0 }, age, 5, 500.0 + (s.t_dhit * 10.0).floor(), 0.9);
    }
    if let (Some(d), true) = (&g.dragon, s.t_slam >= 0.0) {
        if let Some(p) = once(&at::D_DUST, s.time - s.t_slam, 0.5) {
            let x = vx(k, d.x - crate::game::WALL + 0.4);
            put(c, k, x - 66.0, gy - 28.0, p, false, 1.0, [1.0; 3]);
            put(c, k, x - 10.0, gy - 28.0, p, true, 1.0, [1.0; 3]);
        }
    }
    if let Some(d) = g.dragon.as_ref().filter(|d| d.phase == 3) {
        let a = 1.0 - ((d.t - BREAK_AT) / 0.3).abs().min(1.0);
        if a > 0.0 && d.t >= BREAK_AT - 0.05 {
            let (x, y) = scr(k, 0.0, 0.0);
            let dot = k.cs / TILE_PX;
            c.rect(x, y, VIEW.0 * dot, VIEW.1 * dot, 0.0, hex(0xfff3d8).o(0.8 * a));
        }
    }
}

/// Which picture of her swing she is in (make_sprites.py's SWING): winding up, swinging through, following through; none if she is not
/// swinging.
fn swing_frame(g: &Game) -> Option<usize> {
    let p = &g.p;
    let t = p.swing / SWING_S;
    (g.armed() && p.grab <= 0.0 && t < 1.0 && g.state != OVER).then(|| if t < SWING_WIND { 0 } else if t < SWING_HIT_END { 1 } else { 2 })
}
/// The shares of a swing that are its wind-up, and that and its swing through.
const SWING_WIND: f32 = 0.2;
const SWING_HIT_END: f32 = 0.58;

/// The dragon's bone: lying on the ground in the arena, gleaming, until she picks it up; then in her paw, held up in front of her, and
/// lifted from the ground into her paw as she picks it up. Swung, it is a bat: cocked up behind her shoulder as she winds up, level out in
/// front of her as she swings through (a flat white sweep round her front where it has just been), and carried on up past her shoulder
/// as she follows through; it goes where her paws are in each picture of her swing. It is drawn twice, once before her (`behind`: what of it
/// is behind her) and once after.
fn club(c: &mut Canvas, s: &Scene, g: &Game, k: &K, behind: bool) {
    let K { cs, fx0, fy0, jy, time, .. } = *k;
    let dot = cs / TILE_PX;
    let pic = |c: &mut Canvas, x: f32, y: f32, a: f32, flip: bool| {
        let i = ((a.rem_euclid(360.0) / 22.5).round() as usize) % 16;
        sprite(c, k, fx0 + x * dot, fy0 + y * dot, at::D_CLUB[i], flip);
    };
    if let Some(cx) = g.arena.as_ref().and_then(|a| a.club).filter(|_| !behind) {
        let (x, y) = (vx(k, cx), vy(2.0) - 4.0);
        let pulse = 0.5 + 0.5 * sd(time * 300.0);
        c.oval(fx0 + x * dot, fy0 + jy + (y + 3.0) * dot, 0.7 * cs, 0.16 * cs, k.goldc.o(0.2 + 0.25 * pulse));
        pic(c, x - 17.0, y + jy / dot, 90.0, false);
        if fract(time * 0.8) < 0.25 {
            let t = fract(time * 0.8) / 0.25;
            sprite(c, k, fx0 + (x - 4.0 + 18.0 * t) * dot, fy0 + jy + (y - 3.0) * dot, [172.0 + 16.0 * (t * 2.0).floor(), 2180.0, 16.0, 16.0], false);
        }
        //  and an arrow over it, bobbing, until she is near
        if (g.p.x - cx).abs() > 1.2 {
            let b = (sd(time * 260.0) * 3.0).round();
            //  (drawn pixel by pixel, dark round gold: the typeface has no arrow)
            for (pass, col) in [(0, hex(0x3a2a22)), (1, k.goldc)] {
                for row in 0..5 {
                    let half = (4 - row) as f32 + if pass == 0 { 1.0 } else { 0.0 };
                    let (sx, sy) = scr(k, x - half, y - 27.0 + b + row as f32 - if pass == 0 { 1.0 } else { 0.0 });
                    c.rect(sx, sy, (2.0 * half + 1.0) * dot, (if pass == 0 { 3.0 } else { 1.0 }) * dot, 0.0, col);
                }
            }
        }
    }
    let p = &g.p;
    if g.who == 1 {
        return blade(c, s, g, k, behind);
    }
    if !p.club || g.state == OVER {
        return;
    }
    let flip = p.dir < 0.0;
    let px = vx(k, p.x);
    let fy = vy(p.y);
    let far = her_hand(s, g, time, true);
    let (hx, hy) = (px + far.0, fy - far.1);
    if p.grab > 0.0 {
        if behind {
            return;
        }
        //  picking it up: it rises off the ground and turns up into her paw
        let t = 1.0 - p.grab / GRAB_S;
        let e = ((t - 0.25) / 0.6).clamp(0.0, 1.0);
        let e = e * e * (3.0 - 2.0 * e);
        let (gx, gy) = (vx(k, g.club_from) - 17.0, vy(2.0) - 4.0);
        let x = gx + (hx - gx) * e;
        let y = gy + (hy - gy) * e - 14.0 * (std::f32::consts::PI * e).sin();
        pic(c, x, y + jy / dot, 90.0 + (35.0 * p.dir.signum() - 90.0) * e, false);
        return;
    }
    let Some(f) = swing_frame(g) else {
        //  at rest: held up in front of her
        if behind {
            pic(c, hx, hy + jy / dot, 35.0, flip);
        }
        return;
    };
    //  swung: at her paws, pointing as that picture of her swing has it (a little further round as each goes on); behind her while she
    //  winds up
    if behind != (f == 0) {
        return;
    }
    let t = p.swing / SWING_S;
    let (lo, hi) = [(0.0, SWING_WIND), (SWING_WIND, SWING_HIT_END), (SWING_HIT_END, 1.0)][f];
    let e = ((t - lo) / (hi - lo)).clamp(0.0, 1.0);
    let a = at::P_SWING_BONE[f][0] + [-10.0, 22.0, -36.0][f] * (e - 0.5);
    let near = her_hand(s, g, time, false);
    let (hx, hy) = (px + near.0, fy - near.1);
    if f == 1 {
        //  the sweep: round her front, low (it is nearer than she is), from behind her to where the bone is now: brighter towards the bone
        let (sx, sy) = scr(k, px, fy - 20.0);
        let fade = 1.0 - e * 0.5;
        let mut b = 205.0;
        while b > 8.0 {
            let w = 1.0 - (b - 8.0) / 197.0;
            let (x0, y0, x1, y1) = (cd(b) * 48.0 * p.dir, sd(b) * 15.0, cd(b - 15.0) * 48.0 * p.dir, sd(b - 15.0) * 15.0);
            c.line(sx + x0 * dot, sy + y0 * dot, sx + x1 * dot, sy + y1 * dot, (2.0 + 5.0 * w) * dot, WHITE.o((0.25 + 0.7 * w) * fade));
            b -= 14.0;
        }
    }
    pic(c, hx, hy + jy / dot, a, flip);
}

/// Akane's sword. It is in its scabbard (in her own pictures) until she slashes: then it is in her hands, a red blade, swung as Peek swings
/// the bone and pointing as each picture of the swing has it, with a red sweep round her front where it has just been: a short one. With
/// the red katana she picks up in place of the shark, that one is worn across her back; and when she slashes it goes
/// out ahead of her and cuts with her, its sweep as long as the slash then reaches. Drawn twice, as the bone is (`behind` her, and after).
fn blade(c: &mut Canvas, s: &Scene, g: &Game, k: &K, behind: bool) {
    let K { cs, fx0, fy0, jy, time, .. } = *k;
    let dot = cs / TILE_PX;
    let p = &g.p;
    if g.state == OVER {
        return;
    }
    let pic = |c: &mut Canvas, x: f32, y: f32, a: f32, flip: bool| {
        let i = ((a.rem_euclid(360.0) / 22.5).round() as usize) % 16;
        sprite(c, k, fx0 + x * dot, fy0 + y * dot, at::A_BLADE[i], flip);
    };
    let (red, pale) = (hex(0xff3b4a), hex(0xffc2b8));
    let flip = p.dir < 0.0;
    let (px, fy) = (vx(k, p.x), vy(p.y));
    let long = g.long_blade();
    let Some(f) = swing_frame(g) else {
        //  at rest: only the katana, worn across her back as if sheathed there: its grip up past her shoulder behind her, its blade down
        //  behind her body to her other hip (it blinks as its time runs out)
        if long && behind && !(g.sharkt() < 0.2 && fract(time * 6.0) < 0.35) {
            //  (a picture of its own: bigger than the sword in her hands, and nearly upright; its grip is the middle of the picture)
            sprite(c, k, fx0 + (px - 19.0 * p.dir) * dot, fy0 + (fy - 57.0) * dot + jy, at::A_BIG[0], flip);
        }
        return;
    };
    if behind != (f == 0) {
        return;
    }
    let t = p.swing / SWING_S;
    let (lo, hi) = [(0.0, SWING_WIND), (SWING_WIND, SWING_HIT_END), (SWING_HIT_END, 1.0)][f];
    let e = ((t - lo) / (hi - lo)).clamp(0.0, 1.0);
    let a = at::P_SWING_BONE[f][0] + [-10.0, 22.0, -36.0][f] * (e - 0.5);
    let near = her_hand(s, g, time, false);
    let (hx, hy) = (px + near.0, fy - near.1);
    //  how far the slash reaches, from her middle, in the view's pixels: her own width and a critter's, and the sword's
    let far = (0.3 + 0.4 + if long { SLASH_FAR } else { SLASH_NEAR }) * TILE_PX;
    if f == 1 {
        //  the sweep, red, brighter and thicker towards the sword, a pale edge along it. Her own sword's is slight: a thin trail in
        //  front of her only, over the blade's outer half where it has just come down from, soon gone. The katana's goes round her front from behind her to where
        //  the sword is now, long and flat, with the katana at the end of it
        let (sx, sy) = scr(k, px, fy - 20.0);
        let fade = 1.0 - e * if long { 0.5 } else { 0.7 };
        let (rx, ry) = if long { (far, 20.0) } else { (far * 0.86, -17.0) };
        let (from, most, thin, bright) = if long { (205.0, 8.0, 2.0, 1.0) } else { (82.0, 3.2, 1.0, 0.8) };
        let mut b = from;
        while b > 8.0 {
            let w = 1.0 - (b - 8.0) / (from - 8.0);
            let (x0, y0, x1, y1) = (cd(b) * rx * p.dir, sd(b) * ry, cd(b - 15.0) * rx * p.dir, sd(b - 15.0) * ry);
            let thick = (thin + most * w) * dot;
            c.line(sx + x0 * dot, sy + y0 * dot, sx + x1 * dot, sy + y1 * dot, thick, red.o((0.3 + 0.7 * w) * fade * bright));
            if w > if long { 0.35 } else { 0.6 } {
                c.line(sx + x0 * dot, sy + (y0 - 1.0) * dot, sx + x1 * dot, sy + (y1 - 1.0) * dot, thick * 0.35, pale.o(w * fade * bright));
            }
            b -= 14.0;
        }
    }
    pic(c, hx, hy + jy / dot, a, flip);
    if long {
        //  the katana that floats: out ahead of her as she winds up, across the far end of the slash as it cuts, and back
        let out = [0.25 + 0.35 * e, 0.6 + 0.4 * (e * 2.0).min(1.0), 1.0 - 0.75 * e][f];
        let (x, y) = (px + (far - 30.0) * out * p.dir, fy - 24.0 + [-10.0, 0.0, -6.0][f]);
        pic(c, x, y + jy / dot, [40.0 + 50.0 * e, 100.0 + 30.0 * e, 130.0 - 110.0 * e][f], flip);
    }
}

/// A critter gone: a ring, and a small burst of stars. One bitten: a white flash, two rings going out, and a word.
fn bursts(c: &mut Canvas, s: &Scene, g: &Game, k: &K) {
    let K { cs, u, fx0, fy0, jy, cam, .. } = *k;
    let x = fx0 + (g.sx - cam) * cs;
    let y = fy0 + (10.0 - g.sy - 0.25) * cs + jy;
    let sb = s.sb.x.clamp(0.0, 1.0);
    let e = sb * (2.0 - sb);
    if sb < 0.985 {
        c.ring(x, y, (0.2 + 0.7 * e) * cs, (0.2 + 0.7 * e) * cs, 3.0 * u * (1.0 - sb), WHITE.o(0.8 * (1.0 - sb)));
        for n in 0..7 {
            let a = n as f32 * 51.4 + 15.0;
            let (sx, sy) = (x + (0.2 + 1.15 * e) * cs * cd(a), y + (0.2 + 1.15 * e) * cs * sd(a) + 0.5 * cs * sb * sb);
            //  (a picture of the sheet: gold or white, big and then small, turning)
            if sb < 0.8 || fract(k.time * 12.0) < 0.5 {
                let turn = (sb * 10.0 + n as f32).floor() % 2.0;
                sprite(c, k, sx, sy, [172.0 + 16.0 * ((n % 2) as f32 + if sb > 0.55 { 2.0 } else { 0.0 }), 2180.0 + 16.0 * turn, 16.0, 16.0], false);
            }
        }
    }
    let bm = s.bm.x.clamp(0.0, 1.0);
    if bm < 0.985 && g.cut > 0 {
        //  her sword's, and bigger, her red katana's: no word, but the trail of the swing, as a blade's is drawn. A ring seen nearly edge on (a wide, low ellipse,
        //  its far side a little raised), most of the way round: thin as a hair where it starts, behind and above, over the top to the
        //  front, where it swells into a thick white-hot band with a red glow round it, and back along the underside, drawn out to a
        //  point; a few hairlines beside the thick of it. It is drawn round in the first of its time, then thins and goes.
        let (red, deep, pale) = (hex(0xff3b4a), hex(0xb0182a), hex(0xffe0d8));
        let q = bm;
        let fade = (1.6 * (1.0 - q)).min(1.0);
        let side = if g.p.x <= g.sx { 1.0 } else { -1.0 };
        let big = if g.cut == 2 { 1.7 } else { 1.0 };
        let (rx, ry) = ((1.75 + 0.25 * q) * cs * big, (0.58 + 0.06 * q) * cs * big);
        let (ox, oy) = (x - side * 0.35 * cs * big, y);
        let (tc, ts) = (cd(-9.0), sd(-9.0));
        //  (a point of the ring: `a` round it from its far end, clockwise as the screen has it; `m` how much bigger than the ring)
        let pt = |a: f32, m: f32| {
            let (ex, ey) = (rx * m * cd(a), ry * m * sd(a));
            (ox + side * (ex * tc - ey * ts), oy + ex * ts + ey * tc)
        };
        //  (how thick it is, `t` of the way along: a hair over the top, swelling to its thickest under the front, then tapering away)
        let thick = |t: f32| {
            let rise = ((t - 0.3) / 0.28).clamp(0.0, 1.0);
            let fall = ((1.0 - t) / 0.42).clamp(0.0, 1.0);
            0.035 + 0.965 * (rise * rise * (3.0 - 2.0 * rise)) * fall.powf(1.4)
        };
        let shown = (q * 4.5).min(1.0);
        let n = 44;
        let (from, round) = (212.0, 318.0);
        for (wide, col) in [(1.9, deep.o(0.28 * fade)), (1.25, red.o(0.85 * fade)), (0.8, pale.o(fade)), (0.5, WHITE.o(fade))] {
            for i in 0..n {
                let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                if t0 >= shown {
                    break;
                }
                let w = thick((t0 + t1) / 2.0) * 0.36 * cs * big * wide * (1.0 - 0.5 * q);
                //  (the hair of it is only red: no glow, no white)
                if w < 0.6 || (wide < 1.0 && thick((t0 + t1) / 2.0) < 0.12) {
                    continue;
                }
                let ((x0, y0), (x1, y1)) = (pt(from + round * t0, 1.0), pt(from + round * t1, 1.0));
                c.line(x0, y0, x1, y1, w, col);
            }
        }
        //  (hairlines: outside the thick of it, and one trailing off inside)
        for (m, t_from, t_to, col) in [(1.1f32, 0.5f32, 0.86f32, pale), (1.17, 0.56, 0.8, red), (0.9, 0.62, 0.98, red)] {
            let mut t = t_from;
            while t < t_to.min(shown) {
                let ((x0, y0), (x1, y1)) = (pt(from + round * t, m), pt(from + round * (t + 0.03), m));
                c.line(x0, y0, x1, y1, 1.2 * u * big, col.o(0.7 * fade));
                t += 0.03;
            }
        }
    } else if bm < 0.985 {
        c.ellipse(x, y, (0.5 + 2.2 * bm) * cs, WHITE.o(0.85 * (1.0 - bm * 2.2).clamp(0.0, 1.0)));
        let r1 = (0.4 + 2.6 * bm * (2.0 - bm)) * cs;
        c.ring(x, y, r1, r1, 7.0 * u * (1.0 - bm), k.goldc.o(0.9 * (1.0 - bm)));
        let r2 = (0.2 + 1.7 * bm * (2.0 - bm)) * cs;
        c.ring(x, y, r2, r2, 5.0 * u * (1.0 - bm), hex(0xff7a3a).o(0.9 * (1.0 - bm)));
        for n in 0..10 {
            let a = n as f32 * 36.0 + 10.0;
            c.line(x + (0.5 + 1.2 * bm) * cs * cd(a), y + (0.5 + 1.2 * bm) * cs * sd(a), x + (0.9 + 2.6 * bm) * cs * cd(a), y + (0.9 + 2.6 * bm) * cs * sd(a), 5.0 * u * (1.0 - bm), WHITE.o((2.0 * (1.0 - bm)).clamp(0.0, 1.0)));
        }
        c.push_alpha((3.0 * (1.0 - bm)).clamp(0.0, 1.0));
        c.text(if g.who == 1 { "SLASH!" } else { "CHOMP!" }, x, y - (0.9 + 1.1 * bm) * cs, TextOpts { outline: Some((3.0 * u, hex(0x8a1c3a))), ..t(26.0 * u * (1.0 + 0.5 * (1.0 - bm * 4.0).clamp(0.0, 1.0)), 800, 0.5, WHITE) });
        c.pop_alpha();
    }
}
