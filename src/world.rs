//! What is in the view: the sky and what is far away, the ground, what is on it, the critters and Peek.

use crate::canvas::*;
use crate::fx::{Particles, Shape};
use crate::game::{Game, GRAB_S, OVER, PLAY, SHOT_G, SWING_S, VICTORY, WON};
use crate::scene::{cd, fract, md, pk, rnd, sd, Scene, K};

/// How tall the sheet of pictures is, in its own pixels: ten rows of her, 66 each, three of the bite, two of fish, and the critters (see `critter`).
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
    backdrop(c, s, g, k);
    weather(c, s, g, k);
    ground(c, g, k);
    hazards(c, s, g, k);
    dragon(c, g, k);
    lava(c, g, k);
    pickups(c, g, k);
    for (i, e) in g.foes_seen().enumerate() {
        critter(c, g, k, i, e);
    }
    peek(c, s, g, k);
    club(c, g, k);
    shots(c, g, k);
    bursts(c, s, g, k);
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
fn backdrop(c: &mut Canvas, _s: &Scene, _g: &Game, k: &K) {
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
    put(c, k, sunx - 36.0, suny - 36.0, at::MOON[0], false, sun_o * (2.0 * nt - 1.0).clamp(0.0, 1.0), plain);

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
            put(c, k, mx - r[2] / 2.0, vh - r[3] + drop, r, i % 2 == 1, mf[land], night);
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
        let top = vh + (0.6 * px - (2.4 + 1.8 * rnd(f + 70.0)) * px).round();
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
        let stand = |c: &mut Canvas, r: [f32; 4], alpha: f32, tint: [f32; 3]| put(c, k, tx - (r[2] / 2.0).floor(), vh - r[3] + drop, r, i % 2 == 1, alpha, tint);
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
            put(c, k, ox - (r[2] / 2.0).floor(), vh - r[3] + drop, r, flip, bi[5], night);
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
        let (x0, wide, top) = (wx(l.x), (l.w * TILE_PX).round().max(24.0), wy(l.y) - 8.0);
        put(c, k, x0, top, sub(r, 0.0, 0.0, 12.0, r[3]), false, 1.0, [1.0; 3]);
        let mut at_x = 12.0;
        while at_x < wide - 12.0 {
            let part = (wide - 12.0 - at_x).min(112.0);
            put(c, k, x0 + at_x, top, sub(r, 12.0, 0.0, part, r[3]), false, 1.0, [1.0; 3]);
            at_x += part;
        }
        put(c, k, x0 + wide - 12.0, top, sub(r, 124.0, 0.0, 12.0, r[3]), false, 1.0, [1.0; 3]);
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
        sprite(c, k, x, fy, [frame * 34.0, 858.0 + if f.g { 22.0 } else { 0.0 }, 34.0, 22.0], flip);
    }
    //  (a picture of the sheet for each, make_sprites.py's `item`: what is in the bubble rocks)
    for it in &g.items {
        let id = it.id as f32;
        let x = fx0 + (it.x - cam) * cs;
        let y = fy0 + (10.0 - it.y) * cs + jy + 0.07 * cs * sd(time * 160.0 + id * 50.0);
        let row = match it.k { 2 => 1.0, 3 => 2.0, _ => 0.0 };
        sprite(c, k, x, y, [42.0 * ((time * 2.5 + id * 0.37).floor() % 2.0), 1850.0 + row * 42.0, 42.0, 42.0], false);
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
    let (top, w, h, frame, flip) = match e.k {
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
        _ => (1322.0, 36.0, 88.0, if e.dir > 0.45 { 1.0 } else { 0.0 }, g.p.x < e.x),
    };
    let frame = if dead { 2.0 } else { frame };
    sprite(c, k, x, y - (h / 2.0 - 1.0) * dot, [frame * w, top + land * h, w, h], flip);
}

/// Peek, as a pixel-art cat girl: one picture of her sheet (peek.png, drawn by make_sprites.py: five poses across, and down it her face as it is,
/// happy and hurt, then as a shark and as a shark biting, then the same five facing left). A tile and a half tall, standing on her feet, and blinking
/// while nothing can hurt her. Then, as a shark, her bite.
fn peek(c: &mut Canvas, s: &Scene, g: &Game, k: &K) {
    let K { cs, fx0, fy0, jy, time, cam, .. } = *k;
    let p = &g.p;
    let bg = s.bg.x;
    let ph = 1.5 * cs * (1.0 + 0.25 * (bg.clamp(0.0, 1.0) * 2.0).round()); // (she grows in two steps, not smoothly: her pixels stay pixels)
    let pw = ph * 32.0 / 44.0;
    //  (on the view's own pixels)
    let dotv = cs / crate::scene::TILE_PX;
    let px = fx0 + ((p.x - cam) * cs / dotv).round() * dotv;
    let fy = fy0 + jy + ((10.0 - p.y) * cs / dotv).round() * dotv + ph / 44.0;
    let (shark, inv, over) = (p.shark > 0.0, p.inv > 0.0, g.state == OVER);
    let won = g.state == VICTORY || g.state == WON;
    let face = if won { 1 } else if shark && !over { if p.bite > 0.0 { 4 } else { 3 } } else if inv || over { 2 } else if s.joy.x > 0.2 { 1 } else { 0 };
    //  with a star: a glow in all its colours behind her (it flickers as the star runs out), and sparks
    let sk = s.sk.x.clamp(0.0, 1.0);
    c.ellipse(px, fy - ph * 0.5, ph * 0.62, k.rain.o(0.34 * sk * if g.start() < 0.25 { 0.5 + 0.5 * sd(time * 1400.0) } else { 1.0 }));
    c.ellipse(px, fy - ph * 0.5, ph * 0.44, WHITE.o(0.3 * sk));
    //  Her sheet leaves 10 of its 66 rows empty over her ears (her body is drawn small under a big head), so the picture is drawn that much
    //  bigger, from her feet: she stands as tall as she did
    let (mut iw, mut ih) = (pw * 66.0 / 56.0, ph * 66.0 / 56.0);
    //  (picking up the dragon's bone: she bobs down for it and up again)
    if p.grab > 0.0 {
        let t = ((1.0 - p.grab / GRAB_S) / 0.6).min(1.0);
        let squash = 0.14 * (std::f32::consts::PI * t).sin();
        ih = ((ih * (1.0 - squash)) / dotv).round() * dotv;
        iw = ((iw * (1.0 + 0.5 * squash)) / dotv).round() * dotv;
    }
    let (col, row) = (g.pose() as f32, (face + if p.dir < 0.0 { 5 } else { 0 }) as f32);
    c.image(px - iw / 2.0, fy - ih, iw, ih, [col * 48.0 / SHEET_W, row * 66.0 / SHEET_H, (col + 1.0) * 48.0 / SHEET_W, (row + 1.0) * 66.0 / SHEET_H], if inv && g.state == PLAY && fract(time * 8.0) < 0.5 { 0.45 } else { 1.0 });

    //  a bite: a shark's head comes out ahead of her, opens wide, snaps shut and goes. `t` runs 0 to 1 through it. It is six pictures of the
    //  sheet, under her own (make_sprites.py's `bite`), shown one after another: pixels as big as hers, and moved by whole ones.
    let t = g.bt();
    if t >= 0.999 {
        return;
    }
    let frame = if t < 0.08 { 0 } else if t < 0.16 { 1 } else if t < 0.26 { 2 } else if t < 0.46 { 3 } else if t < 0.54 { 4 } else if t < 0.72 { 5 } else { 0 };
    let dot = ph / 56.0; // one of her pixels
    let e = (t / 0.28).clamp(0.0, 1.0) - 0.6 * ((t - 0.72) / 0.28).clamp(0.0, 1.0); // how far out it is
    let shudder = if t > 0.54 && t < 0.66 { if fract(time * 20.0) < 0.5 { 1.0 } else { -1.0 } } else { 0.0 };
    //  where its jaws meet (20 across and 36 down its picture)
    let hx = px + p.dir * ((-12.0 + 30.0 * e).round() + shudder) * dot;
    let hy = fy - ph * 0.52;
    let (fu, fv) = ((frame % 2) as f32 * 96.0, 660.0 + (frame / 2) as f32 * 66.0);
    let (bw, bh) = (96.0 * dot, 66.0 * dot);
    let (left, u0, u1) = if p.dir < 0.0 { (hx - 76.0 * dot, fu + 96.0, fu) } else { (hx - 20.0 * dot, fu, fu + 96.0) };
    c.image(left, hy - 36.0 * dot, bw, bh, [u0 / SHEET_W, fv / SHEET_H, u1 / SHEET_W, (fv + 66.0) / SHEET_H], if t > 0.86 && fract(time * 15.0) < 0.5 { 0.0 } else { 1.0 });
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

/// The Bone Dragon: one of the wasteland's giants, got up again, and mostly its head: a great skull that fills most of the view, resting on
/// the ground (assets/dragon_skull.py; make_dragon.py's OFFSET says where each part goes from where it stands). It rises out of the ground
/// shaking and breathes; to spit or breathe fire it rears its skull up and drops its jaw, the inside of its mouth glowing; to slam it rears
/// its whole head and brings its chin down on the ground. Its eye is a coal in its socket. It flashes white when a bone hits it, and at the
/// end shakes, falls to bits into the ground and is a heap of bones.
fn dragon(c: &mut Canvas, g: &Game, k: &K) {
    let Some(d) = &g.dragon else { return };
    let time = k.time;
    let (bx, gy) = (vx(k, d.x), vy(2.0));
    if bx < -300.0 || bx > VIEW.0 + 300.0 {
        return;
    }
    if d.phase == 0 {
        //  under the ground: nothing to see, until it rises
        return;
    }
    let pile = |c: &mut Canvas, a: f32| put(c, k, bx - 150.0, gy - 96.0, at::D_PILE[0], false, a, [1.0; 3]);
    if d.phase == 4 {
        return pile(c, 1.0);
    }
    //  how far out of the ground (rising), shaking (rising, and at the end), and how far its pieces have fallen
    let rise = if d.phase == 1 { (d.t / 2.2).min(1.0) } else { 1.0 };
    let rise = 1.0 - (1.0 - rise) * (1.0 - rise);
    let shake = if d.phase == 1 && d.t < 2.2 { 2.0 } else if d.phase == 3 && d.t < 1.6 { 3.0 } else { 0.0 };
    let jx = if shake > 0.0 { (sd(time * 2900.0) * shake).round() } else { 0.0 };
    let (ox, oy) = (bx + jx, gy + ((1.0 - rise) * 340.0).round());
    let cut = if d.phase == 1 { gy + 4.0 } else { VIEW.1 };
    let flash = if d.phase == 2 { (1.0 - d.hurt / 0.16).clamp(0.0, 1.0) } else if d.phase == 3 && d.t < 1.6 { if fract(time * 10.0) < 0.5 { 0.8 } else { 0.0 } } else { 0.0 };
    let fall = |i: f32| if d.phase == 3 { ((d.t - 1.5 - 0.12 * i).max(0.0)).powi(2) * 260.0 } else { 0.0 };
    let gone = |i: f32| if d.phase == 3 { 1.0 - ((d.t - 2.2 - 0.12 * i) / 0.9).clamp(0.0, 1.0) } else { 1.0 };
    let (cut3, tint) = if d.phase == 3 { (gy + 6.0, [1.0 - 0.3 * (d.t / 3.0).min(1.0); 3]) } else { (cut, [1.0; 3]) };
    if d.phase == 3 && d.t > 1.5 {
        pile(c, ((d.t - 1.7) / 1.0).clamp(0.0, 1.0));
    }
    //  (it breathes: its head rises and falls a pixel or two)
    let breathe = if d.phase == 2 { (sd(time * 110.0) * 2.0).round() } else { 0.0 };
    //  the skull's corner in the view, and the hinge of its jaw; how far the whole head is reared (to slam), and the skull and jaw apart (its
    //  mouth open)
    let (sx0, sy0) = (ox + SKULL.0, oy + SKULL.1 - LIFT + breathe);
    let hinge = (sx0 + HINGE.0, sy0 + HINGE.1);
    let tilt = 16.0 * d.claw;
    let (up, down) = (tilt + 20.0 * d.mouth, tilt - 3.0 * d.mouth);
    let dot = k.cs / TILE_PX;
    let scr = |(x, y): (f32, f32)| (k.fx0 + x * dot, k.fy0 + k.jy + y * dot);
    //  a point of the skull's (or the jaw's) own space, where it is in the view with the head turned `deg` about the hinge
    let turned = |(px, py): (f32, f32), deg: f32| {
        let (s, co) = deg.to_radians().sin_cos();
        let (x, y) = (sx0 + px - hinge.0, sy0 + py - hinge.1);
        (hinge.0 + co * x - s * y, hinge.1 + s * x + co * y)
    };
    let part = |c: &mut Canvas, i: f32, deg: f32, (dx, dy): (f32, f32), r: [f32; 4], white: [f32; 4]| {
        let (hx, hy) = scr(hinge);
        c.push_turn(hx, hy + fall(i).round() * dot, deg);
        let (x, y) = (sx0 + dx, sy0 + dy + fall(i).round());
        let a = gone(i);
        dpart(c, k, x, y, r, cut3, a, tint);
        if flash > 0.0 {
            dpart(c, k, x, y, white, cut3, a * flash, [1.0; 3]);
        }
        c.pop();
    };
    //  its claw, on the ground under its jaw, holding its head up (behind the jaw): lifted about its elbow as its head rears to slam, and
    //  down hard with it; a shadow on the ground under it
    if d.phase == 2 || (d.phase == 1 && rise > 0.95) {
        let (gx, gyy) = scr((ox + SKULL.0 + CLAW_X + 110.0, gy));
        c.oval(gx, gyy, 120.0 * dot, 5.0 * dot, hex(0x1a1010).o(0.28 * (1.0 - d.claw)));
    }
    {
        let (x, y) = (ox + SKULL.0 + CLAW_X, oy - CLAW_TOP + fall(2.0).round());
        let (ex, ey) = scr((x + ELBOW.0, y + ELBOW.1));
        c.push_turn(ex, ey, 22.0 * d.claw);
        dpart(c, k, x, y, at::D_CLAW[0], cut3, gone(2.0), tint);
        if flash > 0.0 {
            dpart(c, k, x, y, at::D_CLAW[1], cut3, gone(2.0) * flash, [1.0; 3]);
        }
        c.pop();
    }
    part(c, 1.0, down, (0.0, JAW_TOP), at::D_JAW[0], at::D_JAW[1]);
    part(c, 0.0, up, (0.0, 0.0), at::D_SKULL[0], at::D_SKULL[1]);
    //  its eye, a coal in the socket (it flares when it is about to spit, as it rises, and before it breathes fire)
    if d.phase < 3 || d.t < 1.5 {
        let (ex, ey) = turned(EYE, up);
        let ey = ey + fall(0.0);
        if ey < cut3 {
            let flicker = 0.9 + 0.1 * sd(time * 1700.0) * sd(time * 610.0);
            let lit = (0.6 + 0.4 * d.mouth.max(d.charge).max(if d.phase == 1 { 1.0 } else { 0.0 })) * gone(0.0) * flicker;
            let (sx, sy) = scr((ex, ey));
            c.ellipse(sx, sy, 0.75 * k.cs, hex(0xff3010).o(0.1 * lit));
            c.ellipse(sx, sy, 0.48 * k.cs, hex(0xff4a14).o(0.22 * lit));
            c.ellipse(sx, sy, 0.34 * k.cs, hex(0xff6a20).o(0.6 * lit));
            c.ellipse(sx, sy, 0.24 * k.cs, hex(0xffc060).o(0.95 * lit));
            c.ellipse(sx, sy, 0.1 * k.cs, WHITE.o(lit));
        }
    }
    //  where its fire comes from: the middle of its open mouth
    let mouth = {
        let (a, b) = (turned(MOUTH_AT, up), turned((MOUTH_AT.0, MOUTH_AT.1 + 8.0), down));
        ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
    };
    //  its fire: before and while it spits fireballs, a glow in its mouth swells
    if d.charge > 0.0 {
        let (sx, sy) = scr(mouth);
        let f = d.charge * (0.85 + 0.15 * sd(time * 2200.0));
        c.ellipse(sx, sy, 2.0 * k.cs * f, hex(0xff4010).o(0.16 * f));
        c.ellipse(sx, sy, 1.0 * k.cs * f, hex(0xff8a3a).o(0.35 * f));
        c.ellipse(sx, sy, 0.45 * k.cs * f, hex(0xffe0a0).o(0.6 * f));
    }
}

/// Where the dragon's head is, as assets/dragon_skull.py and make_dragon.py draw it: the skull's corner from where the dragon stands, the
/// hinge of its jaw, the top of the jaw's picture, the middle of its eye socket and of its mouth (all in the skull's own space).
const SKULL: (f32, f32) = (-255.0, -308.0);
const HINGE: (f32, f32) = (384.0, 240.0);
const JAW_TOP: f32 = 196.0;
const EYE: (f32, f32) = (306.0, 166.0);
const MOUTH_AT: (f32, f32) = (150.0, 236.0);
/// How far its head is held up off the ground on its claw; and the claw's picture: its top over the ground, and the elbow it turns about
/// (in its own picture).
const LIFT: f32 = 58.0;
const CLAW_TOP: f32 = 96.0;
/// (tucked under the back of its head, from the left edge of the skull's picture)
const CLAW_X: f32 = 172.0;
const ELBOW: (f32, f32) = (280.0, 0.0);

/// The lava its fireballs leave: a splash as each comes down, then a pool that spreads, bubbles and glows, and darkens as it cools.
fn lava(c: &mut Canvas, g: &Game, k: &K) {
    let gy = vy(2.0);
    let dot = k.cs / TILE_PX;
    for (n, p) in g.pools.iter().enumerate() {
        let x = vx(k, p.x);
        let grow = (p.t / 0.15).min(1.0);
        let cool = ((p.life - p.t) / 0.5).clamp(0.0, 1.0);
        let half = p.w / 2.0 * TILE_PX * (0.4 + 0.6 * grow);
        let at = |x: f32, y: f32| (k.fx0 + x * dot, k.fy0 + k.jy + y * dot);
        let (sx, sy) = at(x, gy + 2.0);
        //  its glow on the air over it, its crust, the lava, and the brightest of it in the middle
        c.oval(sx, sy - 6.0 * dot, (half + 12.0) * dot, 16.0 * dot, hex(0xff5010).o(0.16 * cool));
        c.oval(sx, sy, (half + 3.0) * dot, 7.0 * dot, mix(hex(0x2a0a06), hex(0x3a1008), cool));
        c.oval(sx, sy, half * dot, 5.0 * dot, mix(hex(0x4a1a0e), hex(0xd8340e), cool));
        c.oval(sx, sy - 0.5 * dot, half * 0.7 * dot, 3.0 * dot, mix(hex(0x5a2210), hex(0xff8a24), cool));
        c.oval(sx - half * 0.2 * dot, sy - 1.0 * dot, half * 0.3 * dot, 1.5 * dot, hex(0xffd27a).o(0.9 * cool));
        //  flames licking up off it, each rising and falling on its own (low as it cools)
        let tongues = ((half * 2.0) / 9.0).max(2.0) as usize;
        for f in 0..tongues {
            let fx = x - half * 0.8 + half * 1.6 * (f as f32 + 0.5) / tongues as f32;
            let lick = 0.5 + 0.5 * sd(k.time * (820.0 + 61.0 * ((f + n) % 5) as f32) + f as f32 * 97.0 + n as f32 * 31.0);
            let tall = (10.0 + 16.0 * lick) * grow * cool;
            let (tx, ty) = at(fx, gy - tall * 0.4);
            c.oval(tx, ty, 5.0 * dot, tall * 0.55 * dot, hex(0xd8300c).o(0.55 * cool));
            let (tx, ty) = at(fx, gy - tall * 0.3);
            c.oval(tx, ty, 3.2 * dot, tall * 0.38 * dot, hex(0xff8a24).o(0.8 * cool));
            let (tx, ty) = at(fx, gy - tall * 0.15);
            c.oval(tx, ty, 1.8 * dot, tall * 0.2 * dot, hex(0xffd27a).o(0.9 * cool));
        }
        //  bubbles that swell and burst, each on its own time
        for b in 0..4 {
            let ph = fract(k.time * (0.9 + 0.23 * b as f32) + n as f32 * 0.37 + b as f32 * 0.29);
            let bx = x + (((b * 37 + n * 13) % 11) as f32 / 10.0 - 0.5) * half * 1.4;
            let (bx, by) = at(bx, gy + 1.0 - 4.0 * ph);
            c.ellipse(bx, by, (1.0 + 2.0 * ph) * dot, hex(0xffb050).o((1.0 - ph) * 0.9 * cool));
        }
        //  the splash as it comes down: drops thrown up and out
        if p.t < 0.45 {
            let t = p.t / 0.45;
            for d in 0..8 {
                let a = (200.0 + 140.0 * d as f32 / 7.0).to_radians();
                let (dx, dy) = (a.cos() * 40.0 * t, a.sin() * 34.0 * t + 60.0 * t * t);
                let (px, py) = at(x + dx, gy + dy);
                c.ellipse(px, py, 2.5 * dot * (1.0 - t * 0.5), hex(0xff8a24).o(1.0 - t));
            }
        }
    }
}

/// What the dragon throws: bones turning as they fly (a shadow under each on the ground), bones rolling, spikes of bone running out of the
/// ground, and a bone she hit, going back, gold and fast.
fn shots(c: &mut Canvas, g: &Game, k: &K) {
    let gy = vy(2.0);
    let dot = k.cs / TILE_PX;
    for s in &g.shots {
        let (x, y) = (vx(k, s.x), vy(s.y));
        match s.k {
            5 => {
                //  a fireball: where it will come down, a glow on the ground that grows as it comes; and the ball, a flickering core with
                //  a trail of fire behind it
                let fall = s.y - 2.0;
                let tl = (s.vy + (s.vy * s.vy + 2.0 * SHOT_G * fall.max(0.0)).sqrt()) / SHOT_G;
                let lx = vx(k, s.x + s.vx * tl);
                let near = (1.0 - tl / 0.8).clamp(0.0, 1.0);
                let pulse = 0.7 + 0.3 * sd(k.time * 1500.0);
                let (gx, gyy) = (k.fx0 + lx * dot, k.fy0 + k.jy + gy * dot);
                c.oval(gx, gyy, (0.4 + 0.35 * near) * k.cs, (0.12 + 0.06 * near) * k.cs, hex(0xff4010).o((0.2 + 0.35 * near) * pulse));
                c.oval(gx, gyy, (0.2 + 0.2 * near) * k.cs, (0.06 + 0.03 * near) * k.cs, hex(0xffb050).o((0.2 + 0.4 * near) * pulse));
                let n = (s.vx * s.vx + s.vy * s.vy).sqrt().max(0.01);
                let (ux, uy) = (-s.vx / n, s.vy / n);
                for i in (1..6).rev() {
                    let t = i as f32 / 5.0;
                    let (tx, ty) = (k.fx0 + (x + ux * 9.0 * i as f32) * dot, k.fy0 + k.jy + (y + uy * 9.0 * i as f32) * dot);
                    c.ellipse(tx, ty, (0.32 - 0.04 * i as f32) * k.cs, hex(0xff5a14).o(0.45 * (1.0 - t)));
                }
                let (sx, sy) = (k.fx0 + x * dot, k.fy0 + k.jy + y * dot);
                let f = 0.9 + 0.1 * sd(k.time * 2600.0 + s.x * 300.0);
                c.ellipse(sx, sy, 0.6 * k.cs * f, hex(0xff3010).o(0.28));
                c.ellipse(sx, sy, 0.38 * k.cs * f, hex(0xff6a1e));
                c.ellipse(sx, sy, 0.24 * k.cs * f, hex(0xffb24a));
                c.ellipse(sx - 0.05 * k.cs, sy - 0.05 * k.cs, 0.11 * k.cs, hex(0xfff0c0));
            }
            3 => {
                let f = if s.age < 0.05 { 0 } else if s.age < 0.1 { 1 } else { 2 };
                put(c, k, x - 38.0, gy - 88.0, at::D_SPIKES[f], false, 1.0, [1.0; 3]);
            }
            _ => {
                if s.k == 1 {
                    let h = ((y - gy).abs() / 200.0).min(1.0);
                    c.oval(k.fx0 + x * dot, k.fy0 + k.jy + gy * dot, (0.5 - 0.2 * h) * k.cs, (0.13 - 0.05 * h) * k.cs, BLACK.o(0.3 - 0.15 * h));
                }
                let (sx, sy) = (k.fx0 + x * dot, k.fy0 + k.jy + y * dot);
                if s.k == 4 {
                    c.ellipse(sx, sy, 0.7 * k.cs, k.goldc.o(0.35));
                }
                let i = ((s.turn.rem_euclid(180.0) / 22.5).round() as usize) % 8;
                put(c, k, x - 20.0, y - 20.0, at::D_BONE[i], false, 1.0, if s.k == 4 { [1.0, 0.92, 0.55] } else { [1.0; 3] });
            }
        }
    }
}

/// The dragon's bone: lying on the ground in the arena, gleaming, until she picks it up; then in her paw, up held up in front of her, swung
/// round in front of her when she swings it (a white sweep behind it), and lifted from the ground into her paw as she picks it up.
fn club(c: &mut Canvas, g: &Game, k: &K) {
    let K { cs, fx0, fy0, jy, time, .. } = *k;
    let dot = cs / TILE_PX;
    let pic = |c: &mut Canvas, x: f32, y: f32, a: f32, flip: bool| {
        let i = ((a.rem_euclid(360.0) / 22.5).round() as usize) % 16;
        sprite(c, k, fx0 + x * dot, fy0 + y * dot, at::D_CLUB[i], flip);
    };
    if let Some(cx) = g.arena.as_ref().and_then(|a| a.club) {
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
            c.text("▼", fx0 + x * dot, fy0 + jy + (y - 26.0 + b) * dot, TextOpts { outline: Some((2.0 * k.u, hex(0x3a2a22))), ..t(14.0 * k.u, 800, 0.5, k.goldc) });
        }
    }
    let p = &g.p;
    if !p.club || g.state == OVER {
        return;
    }
    let flip = p.dir < 0.0;
    let px = vx(k, p.x);
    let fy = vy(p.y);
    let (hx, hy) = (px + 8.0 * p.dir, fy - 14.0);
    if p.grab > 0.0 {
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
    let t = p.swing / SWING_S;
    let rest = 35.0;
    let a = if t >= 1.0 {
        rest
    } else if t < 0.55 {
        let e = t / 0.55;
        -60.0 + 205.0 * (1.0 - (1.0 - e) * (1.0 - e))
    } else {
        145.0 + (rest - 145.0) * ((t - 0.55) / 0.45)
    };
    //  the sweep: a fan of white lines where it has just been
    if t < 0.7 {
        let fade = 1.0 - t / 0.7;
        let (sx, sy) = (fx0 + hx * dot, fy0 + jy + hy * dot);
        let span = a.min(145.0);
        let mut b = -60.0;
        while b < span {
            let r = cd(b - 90.0);
            let (ux, uy) = (r * p.dir, sd(b - 90.0));
            c.line(sx + ux * 14.0 * dot, sy + uy * 14.0 * dot, sx + ux * 40.0 * dot, sy + uy * 40.0 * dot, 4.0 * dot, WHITE.o(0.45 * fade * ((b + 60.0) / (span + 60.0).max(1.0))));
            b += 12.0;
        }
    }
    pic(c, hx, hy + jy / dot, a, flip);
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
    if bm < 0.985 {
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
        c.text("CHOMP!", x, y - (0.9 + 1.1 * bm) * cs, TextOpts { outline: Some((3.0 * u, hex(0x8a1c3a))), ..t(26.0 * u * (1.0 + 0.5 * (1.0 - bm * 4.0).clamp(0.0, 1.0)), 800, 0.5, WHITE) });
        c.pop_alpha();
    }
}
