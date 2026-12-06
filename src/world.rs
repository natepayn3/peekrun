//! What is in the view: the sky and what is far away, the ground, what is on it, the critters and Peek.

use crate::canvas::*;
use crate::fx::{Particles, Shape};
use crate::game::{Game, OVER, PLAY};
use crate::scene::{cd, fish, fract, md, nip, pk, rnd, sd, shark_icon, spark5, star_face, Scene, K};

static DARK: Col = hex(0x1a1a1a);

pub fn draw(c: &mut Canvas, s: &mut Scene, g: &Game, k: &K) {
    backdrop(c, s, g, k);
    weather(c, s, g, k);
    ground(c, g, k);
    hazards(c, s, g, k);
    pickups(c, g, k);
    for (i, e) in g.foes_seen().enumerate() {
        critter(c, g, k, i, e);
    }
    peek(c, s, g, k);
    bursts(c, s, g, k);
}

/// The sky, and what is far away: stars at night, a sun that is a moon by then, clouds and hills going by slower than the ground.
fn backdrop(c: &mut Canvas, _s: &Scene, _g: &Game, k: &K) {
    let K { cs, u, fx0, fy0, fw, fh, jy, time, cam, nt, bi, .. } = *k;
    c.rect(fx0, fy0 + jy, fw, fh, 0.0, Paint::Linear([fx0, fy0], [fx0, fy0 + fh], &[(0.0, k.sky_a), (1.0, k.sky_b)]));
    for i in 0..16 {
        let f = i as f32;
        c.ellipse(fx0 + rnd(f * 3.0 + 1.0) * fw, fy0 + rnd(f * 3.0 + 2.0) * fh * 0.55 + jy, (1.2 + 1.6 * rnd(f * 3.0 + 3.0)) * u, WHITE.o(nt * (1.0 - bi[3]) * (0.5 + 0.4 * sd(time * 90.0 + f * 70.0))));
    }
    let open = (1.0 - bi[3] - bi[4]).clamp(0.0, 1.0);
    let (sunx, suny) = (fx0 + 14.6 * cs, fy0 + 1.9 * cs + jy);
    c.ellipse(sunx, suny, 0.95 * cs, mix(hex(0xffe08a), hex(0xf4f6ff), nt).o(0.9 * open * (1.0 - 0.4 * bi[5])));
    c.ellipse(fx0 + 14.95 * cs, fy0 + 1.7 * cs + jy, 0.8 * cs, k.sky_a.o(nt * open * 1.0));
    let foot = fy0 + fh + jy;

    //  the city: a low sun in bands, and towers far off with lit floors and a light that blinks on each mast
    if bi[4] > 0.01 {
        c.push_alpha(bi[4]);
        c.ellipse(fx0 + 12.6 * cs, fy0 + 3.6 * cs + jy, 2.0 * cs, Paint::Linear([fx0, fy0 + 1.6 * cs], [fx0, fy0 + 5.6 * cs], &[(0.0, hex(0xffe14a)), (1.0, hex(0xff2bd6))]));
        for i in 0..6 {
            let f = i as f32;
            c.rect(fx0 + 10.4 * cs, fy0 + (3.5 + 0.36 * f) * cs + jy, 4.4 * cs, (0.05 + 0.035 * f) * cs, 0.0, mix(k.sky_a, k.sky_b, 0.36 + 0.036 * f));
        }
        let tc = mix(hex(0x1a1244), k.sky_b, 0.3);
        for i in 0..11 {
            let f = i as f32;
            let tx = fx0 + (md(f * 2.7 + 1.2 * rnd(f + 400.0) - cam * 0.12, 29.7) - 3.0) * cs;
            let tw = (1.1 + 1.1 * rnd(f + 410.0)) * cs;
            let th = (2.6 + 3.6 * rnd(f + 420.0)) * cs;
            c.rect(tx, foot - th, tw, th, 0.0, tc);
            c.rect(tx, foot - th, 0.12 * tw, th, 0.0, WHITE.o(0.05));
            for r in 0..6 {
                let rf = r as f32;
                if (0.5 + 0.52 * rf) * cs < th {
                    c.rect(tx + 0.14 * tw, foot - th + (0.3 + 0.52 * rf) * cs, 0.72 * tw * (0.5 + 0.5 * rnd(f * 7.0 + rf + 430.0)), 0.1 * cs, 0.0, pk((i + r) % 3, [k.neon_a, k.neon_b, hex(0xffe14a)]).o(0.3 + 0.25 * rnd(f * 5.0 + rf + 440.0)));
                }
            }
            if i % 2 == 0 {
                c.line(tx + 0.5 * tw, foot - th, tx + 0.5 * tw, foot - th - 0.5 * cs, 1.5 * u, tc);
                c.ellipse(tx + 0.5 * tw, foot - th - 0.5 * cs, 0.05 * cs, hex(0xff4d5e).o(0.3 + 0.7 * (sd(time * 200.0 + f * 70.0) * 4.0).clamp(0.0, 1.0)));
            }
        }
        c.pop_alpha();
    }
    //  mountains, far off and slow: peaks with snow on them (more of it over the ice), flat-topped mesas over the desert
    if bi[3] + bi[4] < 0.99 {
        c.push_alpha(open);
        for i in 0..6 {
            let f = i as f32;
            let mx = fx0 + (md(f * 5.6 - cam * 0.07, 33.6) - 6.0) * cs;
            let mh = (4.7 + 2.3 * rnd(f + 90.0)) * cs;
            let mw = (3.3 + 1.3 * rnd(f + 95.0)) * cs;
            let peak = 1.0 - bi[2];
            c.fill(Pa::at(mx, foot).m(-mw, 0.0).l(-0.12 * mw, -mh).l(0.1 * mw, -0.97 * mh).l(0.01 * mw, -0.55 * mh).l(0.26 * mw, 0.0).z(), k.mntc.o(peak));
            c.fill(Pa::at(mx, foot).m(0.1 * mw, -0.97 * mh).l(mw, 0.0).l(0.22 * mw, 0.0).l(-0.02 * mw, -0.55 * mh).z(), mix(k.mntc, BLACK, 0.1).o(peak));
            c.fill(Pa::at(mx, foot).m(-0.12 * mw, -mh).l(0.1 * mw, -0.97 * mh).l(0.34 * mw, -0.68 * mh).l(0.14 * mw, -0.78 * mh).l(0.0, -0.66 * mh).l(-0.16 * mw, -0.79 * mh).l(-0.36 * mw, -0.7 * mh).z(), WHITE.o((0.7 + 0.3 * bi[1]) * peak * (1.0 - bi[5]) * 0.8));
            //  a ridge down its dark side
            c.stroke(Pa::at(mx, foot).m(0.1 * mw, -0.97 * mh).l(0.3 * mw, -0.6 * mh).l(0.4 * mw, -0.34 * mh).l(0.62 * mw, 0.0), 0.05 * cs, BLACK.o(0.1 * peak));
            if bi[2] > 0.003 {
                c.fill(Pa::at(mx, foot).m(-mw, 0.0).l(-0.72 * mw, -0.6 * mh).l(-0.2 * mw, -0.6 * mh).l(-0.12 * mw, -0.7 * mh).l(0.5 * mw, -0.7 * mh).l(0.74 * mw, -0.52 * mh).l(mw, 0.0).z(), k.mntc.o(bi[2]));
                c.line(mx - 0.76 * mw, foot - 0.46 * mh, mx + 0.78 * mw, foot - 0.46 * mh, 0.1 * cs, WHITE.o(0.16 * bi[2]));
                c.line(mx - 0.86 * mw, foot - 0.3 * mh, mx + 0.88 * mw, foot - 0.3 * mh, 0.16 * cs, BLACK.o(0.1 * bi[2]));
            }
        }
        for i in 0..5 {
            let f = i as f32;
            let cx = fx0 + (md(f * 5.3 + 2.0 - cam * 0.12, 25.0) - 3.5) * cs;
            let cy = fy0 + (1.0 + 1.1 * rnd(f + 40.0) + (i % 2) as f32 * 1.3) * cs + jy;
            let cc = WHITE.o(0.3 * (1.0 - 0.55 * nt));
            c.oval(cx, cy, 0.55 * cs * 1.9, 0.55 * cs * 0.62, cc);
            c.ellipse(cx - 0.35 * cs, cy - 0.3 * cs, 0.42 * cs, cc);
            c.ellipse(cx + 0.3 * cs, cy - 0.38 * cs, 0.5 * cs, cc);
        }
        c.pop_alpha();
    }
    for i in 0..7 {
        let f = i as f32;
        let hx = fx0 + (md(f * 4.4 - cam * 0.3, 30.8) - 6.0) * cs;
        let hr = (2.4 + 1.8 * rnd(f + 70.0)) * cs;
        let hy = fy0 + fh + 0.6 * cs + jy;
        c.oval(hx, hy, hr * 1.25, hr, k.hill);
        //  light on its shoulder, and on its slopes clumps of bushes (drifts of snow; scrub; boulders)
        c.oval(hx - 0.3 * hr, hy - 0.72 * hr, 0.34 * hr * 1.7, 0.34 * hr * 0.5, WHITE.o(0.09 + 0.12 * bi[1]));
        let bc = mix(mix(mix(mix(k.hill, BLACK, 0.14), WHITE, 0.6 * bi[1]), hex(0x8a5a2a), 0.3 * bi[2]), BLACK, 0.35 * bi[3]);
        for b in 0..5 {
            let n = f * 11.0 + b as f32 * 3.0;
            let a = 215.0 + 110.0 * rnd(n + 200.0);
            let d = 0.62 + 0.3 * rnd(n + 201.0);
            let q = (0.13 + 0.12 * rnd(n + 202.0)) * cs;
            let (bx, by) = (hx + 1.25 * d * hr * cd(a), hy + d * hr * sd(a));
            c.oval(bx, by, q * 1.5, q, bc);
            c.oval(bx - 0.3 * q, by - 0.3 * q, 0.5 * q * 1.5, 0.5 * q, WHITE.o(0.1 + 0.3 * bi[1]));
        }
    }

    //  a line of trees nearer by, their feet behind the ground: round ones over the meadow, firs with snow on them over the ice, tall
    //  cactuses over the desert
    for i in 0..9 {
        let f = i as f32;
        let tx = fx0 + (md(f * 3.1 + 1.4 * rnd(f + 120.0) - cam * 0.45, 27.9) - 4.0) * cs;
        let th = (3.5 + 2.3 * rnd(f + 130.0)) * cs;
        let tq = (0.8 + 0.35 * rnd(f + 140.0)) * cs;
        let all = bi[1] + bi[2] + bi[3] + bi[4] + bi[5];
        if all < 0.99 {
            c.push_alpha((1.0 - all).clamp(0.0, 1.0));
            c.rect(tx - 0.14 * cs, foot - th, 0.28 * cs, th, 0.0, k.trunkc);
            c.line(tx, foot - th * 0.7, tx + 0.5 * tq, foot - th * 0.7 - 0.5 * tq, 0.12 * cs, k.trunkc);
            c.ellipse(tx - 0.55 * tq, foot - th - 0.1 * tq, 0.75 * tq, k.leafd);
            c.ellipse(tx + 0.6 * tq, foot - th - 0.05 * tq, 0.7 * tq, k.leafd);
            c.ellipse(tx, foot - th - 0.55 * tq, 0.95 * tq, k.leafc);
            c.ellipse(tx - 0.3 * tq, foot - th - 0.85 * tq, 0.4 * tq, WHITE.o(0.18));
            c.pop_alpha();
        }
        if bi[1] > 0.01 {
            c.push_alpha(bi[1]);
            c.rect(tx - 0.12 * cs, foot - th, 0.24 * cs, th, 0.0, k.trunkc);
            for n in 0..3 {
                let nf = n as f32;
                let y = foot - th - (1.9 - 0.75 * nf) * tq;
                c.fill(Pa::at(tx, y).m(-(0.55 + 0.3 * nf) * tq, 1.1 * tq).l(0.0, 0.0).l((0.55 + 0.3 * nf) * tq, 1.1 * tq).z(), k.firc);
                c.fill(Pa::at(tx, y).m(-(0.22 + 0.12 * nf) * tq, 0.44 * tq).l(0.0, 0.0).l((0.22 + 0.12 * nf) * tq, 0.44 * tq).l(0.1 * tq, 0.34 * tq).l(0.0, 0.46 * tq).l(-0.1 * tq, 0.34 * tq).z(), WHITE.o(0.9));
            }
            c.pop_alpha();
        }
        if bi[2] > 0.01 {
            c.push_alpha(bi[2]);
            c.rect(tx - 0.2 * cs, foot - th - 0.4 * tq, 0.4 * cs, th + 0.4 * tq, 0.2 * cs, k.cacf);
            c.stroke(Pa::at(tx, foot - th + 0.5 * tq).m(0.0, 0.0).l(-0.6 * tq, 0.0).l(-0.6 * tq, -0.7 * tq), 0.24 * cs, k.cacf);
            c.stroke(Pa::at(tx, foot - th + 0.9 * tq).m(0.0, 0.0).l(0.6 * tq, 0.0).l(0.6 * tq, -0.9 * tq), 0.24 * cs, k.cacf);
            c.rect(tx - 0.1 * cs, foot - th - 0.3 * tq, 0.06 * cs, th, 0.03 * cs, WHITE.o(0.18));
            c.pop_alpha();
        }
        //  the cave: a spike of rock from the floor and one from the roof, a paler face on each
        if bi[3] > 0.01 {
            c.push_alpha(bi[3]);
            c.fill(Pa::at(tx, foot).m(-0.75 * tq, 0.0).l(-0.08 * tq, -0.95 * th).l(0.08 * tq, -0.98 * th).l(0.8 * tq, 0.0).z(), k.rockf);
            c.fill(Pa::at(tx, foot).m(-0.75 * tq, 0.0).l(-0.08 * tq, -0.95 * th).l(-0.05 * tq, 0.0).z(), WHITE.o(0.07));
            c.fill(Pa::at(tx + 1.3 * cs, fy0 + jy).m(-0.7 * tq, 0.0).l(-0.05 * tq, 0.62 * th).l(0.06 * tq, 0.6 * th).l(0.7 * tq, 0.0).z(), k.rockf);
            c.fill(Pa::at(tx + 1.3 * cs, fy0 + jy).m(-0.7 * tq, 0.0).l(-0.05 * tq, 0.62 * th).l(-0.1 * tq, 0.0).z(), WHITE.o(0.07));
            c.pop_alpha();
        }

        //  the city, nearer: dark towers, a sign down the side of each that flickers, lit windows, a rail of light along the roof
        let ch = (3.6 + 3.0 * rnd(f + 130.0)) * cs;
        let cw = (1.5 + 0.9 * rnd(f + 140.0)) * cs;
        let cc = pk(i % 3, [k.neon_a, k.neon_b, hex(0xffe14a)]);
        if bi[4] > 0.01 {
            c.push_alpha(bi[4]);
            c.rect(tx - cw / 2.0, foot - ch, cw, ch, 0.0, hex(0x0d0a24));
            c.rect(tx - cw / 2.0, foot - ch, cw, 0.07 * cs, 0.0, cc.o(0.8));
            c.rect(tx - cw / 2.0 - 0.05 * cs, foot - ch - 0.05 * cs, cw + 0.1 * cs, 0.2 * cs, 0.0, cc.o(0.14));
            for r in 0..5 {
                for n in 0..3 {
                    let lit = rnd(f * 31.0 + r as f32 * 5.0 + n as f32) < 0.55;
                    c.rect(tx - 0.36 * cw + n as f32 * 0.2 * cw, foot - ch + (0.45 + 0.62 * r as f32) * cs, 0.13 * cw, 0.26 * cs, 0.0, (if lit { hex(0xffe9a8) } else { hex(0x2a2550) }).o(0.75));
                }
            }
            c.rect(tx + 0.3 * cw, foot - ch + 0.4 * cs, 0.14 * cw, 2.2 * cs, 0.03 * cs, cc.o(0.55 + 0.4 * (sd(time * 130.0 + f * 77.0) * 6.0 + 5.2).clamp(0.0, 1.0)));
            c.rect(tx + 0.3 * cw - 0.08 * cs, foot - ch + 0.32 * cs, 0.14 * cw + 0.16 * cs, 2.36 * cs, 0.08 * cs, cc.o(0.16));
            c.pop_alpha();
        }
        //  the wasteland: the bones of giants. Every third one a horned skull on its neck, the others ribs standing out of the ground
        if bi[5] > 0.01 && i % 3 == 0 {
            c.push_alpha(bi[5]);
            let q = 1.25 * cw;
            let y = foot - 0.72 * ch;
            let (bonec, boned) = (k.bonec, k.boned);
            //  its neck: knuckles of spine, down into the ground
            for v in 0..7 {
                let vf = v as f32;
                c.oval(tx - 0.5 * q - 0.06 * vf * q, y + (0.3 + 0.36 * vf) * q, 0.2 * q * 1.25, 0.2 * q * 0.8, boned);
                c.oval(tx - 0.5 * q - 0.06 * vf * q, y + (0.27 + 0.36 * vf) * q, 0.15 * q * 1.25, 0.15 * q * 0.7, bonec);
            }
            //  horns, sweeping back and up
            c.stroke(Pa::at(tx, y).m(-0.45 * q, -0.5 * q).c(-1.15 * q, -1.5 * q, -1.3 * q, -0.6 * q), 0.2 * q, boned);
            c.stroke(Pa::at(tx, y).m(0.1 * q, -0.62 * q).c(-0.35 * q, -1.75 * q, -0.75 * q, -0.95 * q), 0.2 * q, bonec);
            //  the skull: a long head with a snout, a brow ridge, a dark eye and nostril, cracks, and fangs along its jaw
            c.fill(Pa::at(tx, y).m(-0.8 * q, 0.1 * q).c(-0.2 * q, -0.72 * q, -0.85 * q, -0.7 * q).c(1.25 * q, -0.12 * q, 0.6 * q, -0.75 * q).c(1.2 * q, 0.3 * q, 1.42 * q, 0.1 * q).l(0.1 * q, 0.34 * q).c(-0.8 * q, 0.1 * q, -0.5 * q, 0.5 * q).z(), bonec);
            c.fill(Pa::at(tx, y).m(-0.8 * q, 0.1 * q).c(-0.5 * q, 0.42 * q, -0.75 * q, 0.34 * q).l(0.1 * q, 0.34 * q).l(1.2 * q, 0.3 * q).c(0.2 * q, 0.12 * q, 0.9 * q, 0.16 * q).z(), boned.o(0.55));
            c.oval(tx - 0.02 * q, y - 0.2 * q, 0.25 * q * 1.2, 0.25 * q * 0.9, hex(0x2a1e18));
            c.ellipse(tx + 0.02 * q, y - 0.17 * q, 0.07 * q, hex(0xff8a3a).o(0.35 + 0.3 * sd(time * 90.0 + f * 50.0)));
            c.stroke(Pa::at(tx, y).m(-0.36 * q, -0.44 * q).c(0.36 * q, -0.4 * q, 0.0, -0.6 * q), 0.09 * q, boned);
            c.oval(tx + 1.02 * q, y - 0.06 * q, 0.08 * q * 1.4, 0.08 * q * 0.8, hex(0x2a1e18));
            c.stroke(Pa::at(tx, y).m(0.35 * q, -0.52 * q).l(0.5 * q, -0.3 * q).l(0.42 * q, -0.16 * q).l(0.6 * q, 0.0), 1.6 * u, boned);
            for n in 0..8 {
                let nf = n as f32;
                c.fill(Pa::at(tx + (0.16 + 0.135 * nf) * q, y + 0.32 * q).m(-0.055 * q, 0.0).l(0.055 * q, 0.0).l(0.0, (0.3 - 0.022 * (nf - 6.0).abs() - 0.1 * (n % 2) as f32) * q).z(), bonec);
            }
            //  its lower jaw, fallen open
            c.fill(Pa::at(tx, y).m(-0.55 * q, 0.5 * q).c(1.1 * q, 0.95 * q, 0.3 * q, 0.62 * q).c(-0.45 * q, 0.8 * q, 0.3 * q, 1.0 * q).z(), boned);
            for n in 0..6 {
                let nf = n as f32;
                c.fill(Pa::at(tx + (0.1 + 0.16 * nf) * q, y + (0.66 + 0.045 * nf) * q).m(-0.05 * q, 0.0).l(0.05 * q, 0.0).l(0.01 * q, -0.2 * q).z(), bonec);
            }
            c.pop_alpha();
        }
        if bi[5] > 0.01 && i % 3 != 0 {
            c.push_alpha(bi[5]);
            for r in 0..4 {
                let rf = r as f32;
                let rx = tx + (rf - 1.5) * 0.62 * cs;
                let rh = ch * (0.95 - 0.12 * (rf - 1.5).abs());
                c.stroke(Pa::at(rx, foot).m(0.0, 0.0).c(1.1 * cs, -rh, -1.3 * cs, -0.95 * rh), (0.3 - 0.02 * rf) * cs, k.boned);
                c.stroke(Pa::at(rx - 0.05 * cs, foot).m(0.0, 0.0).c(1.1 * cs, -rh, -1.3 * cs, -0.95 * rh), (0.17 - 0.012 * rf) * cs, k.bonec);
                c.ellipse(rx + 1.1 * cs, foot - rh, 0.1 * cs, k.bonec);
            }
            c.pop_alpha();
        }
    }

    //  the wasteland, nearer than its bones: what was raised here. Standing stones, a sign cut in each that still glows (a cross
    //  upside down, an eye in a triangle) over lines of writing; between them crosses of black wood set upside down, leaning; and
    //  round the sun a ring and a triangle
    if bi[5] > 0.01 {
        c.push_alpha(0.55 * bi[5]);
        c.ring(sunx, suny, 1.55 * cs, 1.55 * cs, 0.07 * cs, hex(0x3a1410));
        c.stroke(Pa::at(sunx, suny).m(-1.34 * cs, -0.78 * cs).l(1.34 * cs, -0.78 * cs).l(0.0, 1.55 * cs).z(), 0.06 * cs, hex(0x3a1410));
        c.pop_alpha();
        let red = hex(0xff4a2a);
        for o in 0..6 {
            let f = o as f32;
            let ox = fx0 + (md(f * 5.3 + 2.0 * rnd(f + 300.0) - cam * 0.55, 31.8) - 3.0) * cs;
            let oh = (7.0 + 1.3 * rnd(f + 310.0)) * cs;
            let oy = foot - oh + 1.5 * cs; // the middle of its sign
            let og = 0.5 + 0.35 * sd(time * 70.0 + f * 47.0); // which glows, and falters
            c.push_alpha(bi[5]);
            if o % 2 == 0 {
                c.fill(Pa::at(ox, foot).m(-0.62 * cs, 0.0).l(-0.5 * cs, -oh + 0.3 * cs).l(-0.1 * cs, -oh).l(0.45 * cs, -oh + 0.2 * cs).l(0.6 * cs, 0.0).z(), k.stonec);
                c.fill(Pa::at(ox, foot).m(-0.62 * cs, 0.0).l(-0.5 * cs, -oh + 0.3 * cs).l(-0.1 * cs, -oh).l(-0.22 * cs, 0.0).z(), WHITE.o(0.08));
                c.push_alpha(og);
                if o % 4 == 0 {
                    c.line(ox, oy - 0.75 * cs, ox, oy + 0.75 * cs, 0.11 * cs, red);
                    c.line(ox - 0.34 * cs, oy + 0.32 * cs, ox + 0.34 * cs, oy + 0.32 * cs, 0.11 * cs, red);
                } else {
                    c.stroke(Pa::at(ox, oy).m(-0.4 * cs, -0.45 * cs).l(0.4 * cs, -0.45 * cs).l(0.0, 0.6 * cs).z(), 0.08 * cs, red);
                    c.ring(ox, oy - 0.18 * cs, 0.15 * cs * 1.5, 0.15 * cs * 0.8, 0.05 * cs, red);
                    c.ellipse(ox, oy - 0.18 * cs, 0.05 * cs, red);
                }
                c.pop_alpha();
                for n in 0..4 {
                    let y = oy + (1.3 + 0.32 * n as f32) * cs;
                    let r = 0.3 * rnd(f * 7.0 + n as f32);
                    c.line(ox - 0.32 * cs, y, ox + (r - 0.02) * cs, y, 0.05 * cs, red.o(0.45 * og));
                    c.line(ox + (r + 0.08) * cs, y, ox + 0.32 * cs, y, 0.05 * cs, red.o(0.45 * og));
                }
            } else {
                c.push_rot(ox, foot, (rnd(f + 320.0) - 0.5) * 14.0);
                c.rect(ox - 0.17 * cs, foot - oh, 0.34 * cs, oh, 0.0, k.woodc);
                c.rect(ox - 0.95 * cs, foot - 0.62 * oh, 1.9 * cs, 0.32 * cs, 0.0, k.woodc);
                c.rect(ox - 0.17 * cs, foot - oh, 0.1 * cs, oh, 0.0, WHITE.o(0.07));
                if o % 4 == 3 {
                    c.ring(ox, foot - 0.62 * oh + 0.16 * cs, 0.55 * cs, 0.55 * cs, 0.07 * cs, k.woodc);
                }
                c.pop();
            }
            c.pop_alpha();
        }
    }

    //  the cave's roof, nearer: rock with teeth, and under everything the lava's light and the lava itself, down in the pits
    if bi[3] > 0.01 {
        c.push_alpha(bi[3]);
        c.rect(fx0, fy0 + fh - 4.0 * cs + jy, fw, 4.0 * cs, 0.0, Paint::Linear([fx0, fy0 + fh - 4.0 * cs], [fx0, fy0 + fh], &[(0.0, mix(k.sky_a, k.sky_b, 0.6)), (1.0, mix(k.sky_b, k.lavc, 0.5 + 0.06 * sd(time * 110.0)))]));
        c.rect(fx0, fy0 + jy, fw, 0.42 * cs, 0.0, k.soil_c);
        for i in 0..16 {
            let f = i as f32;
            let x = fx0 + (md(f * 1.55 + 0.9 * rnd(f + 300.0) - cam * 0.8, 24.8) - 3.0) * cs;
            let l = (0.35 + 1.25 * rnd(f + 310.0) * rnd(f + 311.0)) * cs;
            let w = (0.26 + 0.2 * rnd(f + 320.0)) * cs;
            let y = fy0 + 0.4 * cs + jy;
            c.fill(Pa::at(x, y).m(-w, 0.0).l(-0.04 * cs, l).l(0.04 * cs, l).l(w, 0.0).z(), k.soil_c);
            c.fill(Pa::at(x, y).m(-w, 0.0).l(-0.04 * cs, l).l(-0.3 * w, 0.0).z(), WHITE.o(0.08));
        }
        c.rect(fx0, fy0 + fh - 0.5 * cs + jy, fw, 0.5 * cs, 0.0, mix(k.lavc, hex(0x7a0c00), 0.3));
        c.rect(fx0, fy0 + fh - 0.5 * cs + jy, fw, 0.09 * cs, 0.0, k.lavh.o(0.7 + 0.25 * sd(time * 170.0)));
        for i in 0..9 {
            let t = fract(time * 0.1 + i as f32 * 0.137);
            c.rect(fx0 + t * fw * 1.1 - 0.05 * fw, fy0 + fh - (0.34 - 0.07 * (i % 3) as f32) * cs + jy, (0.5 + 0.3 * (i % 2) as f32) * cs, 0.05 * cs, 0.025 * cs, k.lavh.o(0.8 * (4.0 * t * (1.0 - t)).clamp(0.0, 1.0)));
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
    s.em[3].draw(c, &Particles { at: (fx0 + fw / 2.0, fy0 + fh), area: (fw, 6.0), count: 60, life: (1.6, 3.6), speed: (40.0, 150.0), direction: -90.0, spread: 36.0, gravity: (0.0, -30.0), size: (3.4 * u, 1.0 * u), colors: (k.lavh, k.lavc), opacity: (0.9, 0.9), shape: Shape::Spark, ..Default::default() }, time, bio == 3, None);
    s.em[4].draw(c, &Particles { at: (fx0 + fw * 0.55, fy0 - 6.0), area: (fw * 1.2, 6.0), count: 110, life: (0.7, 1.2), speed: (620.0, 860.0), direction: 100.0, spread: 3.0, size: (3.2 * u, 2.4 * u), colors: (k.neon_a, k.neon_b), opacity: (0.55, 0.55), shape: Shape::Spark, ..Default::default() }, time, bio == 4, None);
    s.em[5].draw(c, &Particles { at: (fx0 + fw * 1.05, fy0 + fh * 0.5), area: (6.0, fh), count: 60, life: (2.4, 4.5), speed: (140.0, 300.0), direction: 176.0, spread: 14.0, gravity: (0.0, 12.0), size: (3.0 * u, 1.6 * u), colors: (k.dust, hex(0x6a5c50)), opacity: (0.5, 0.5), ..Default::default() }, time, bio == 5, None);
}

/// The ground, as ground.wgsl paints it (earth under turf, ice under snow, sandstone under sand, veined rock under a crust…), what grows on
/// it, and the ledges.
fn ground(c: &mut Canvas, g: &Game, k: &K) {
    let K { cs, u, fx0, fy0, jy, time, cam, .. } = *k;
    let soils = [k.soil, k.soil_i, k.soil_s, k.soil_c, k.soil_t, k.soil_w];
    let tops = [k.grass, k.snow, k.sand, k.crust, k.deck, k.dust];
    let (neon_a, neon_b, grass) = (k.neon_a, k.neon_b, k.grass);
    for gr in &g.ground {
        let b = gr.b as usize;
        let gx = fx0 + (gr.x as f32 - cam) * cs;
        let gy = fy0 + (10.0 - gr.h as f32) * cs + jy;
        let (gw, id) = (gr.w as f32, gr.id as f32);
        c.ground(gx, gy - 0.4 * cs, gw * cs + 0.5, (gr.h as f32 + 0.4) * cs + 12.0, [gr.x as f32, cs, b as f32, 0.0], [(gr.l + 16 * gr.r) as f32, gr.h as f32, gr.lx, gr.lw], soils[b], tops[b]);
        if !gr.deco {
            continue;
        }
        //  what grows on it, four things a stretch: a tuft (of grass; of ice; dry; shards of crystal), a bloom on a stalk (a flower; a frost
        //  flower; a desert one; a mushroom that glows), a lump (a stone; a heap of snow; sandstone; a boulder), a toadstool (in the meadow), spikes
        //  (of ice; of rock with a hot tip) or a dry bush (in the desert), or a fern (a bare twig; a thorn; a crystal)
        for d in 0..4 {
            let df = d as f32;
            let x = gx + (0.35 + (gw - 0.7) * rnd(id * 7.0 + df * 13.0)) * cs;
            let kind = (rnd(id * 3.0 + df * 5.0) * 5.0).floor() as i32;
            let q = (0.75 + 0.5 * rnd(id + df * 17.0)) * cs;
            match kind {
                0 => {
                    for n in 0..3 {
                        let nf = n as f32 - 1.0;
                        c.line(x + nf * 0.07 * q, gy + 0.03 * cs, x + nf * 0.2 * q, gy - (0.3 - 0.07 * nf.abs()) * q, 2.4 * u, pk(b, [mix(grass, BLACK, 0.22), hex(0xd8f0ff), hex(0xc9a05a), hex(0xff9a3a), neon_a, hex(0x8f7f5e)]));
                    }
                }
                1 => {
                    c.line(x, gy + 0.03 * cs, x + 0.03 * q, gy - 0.34 * q, 2.0 * u, pk(b, [mix(grass, BLACK, 0.3), hex(0xa9d4f0), hex(0x9a8a4a), hex(0xcfc4d6), hex(0x8a93a3), hex(0xd8cfb8)]));
                    let (bx, by) = (x + 0.03 * q, gy - 0.38 * q);
                    c.ellipse(bx, by, 0.13 * q, pk(b, [pk((rnd(id + df) * 3.0).floor() as usize, [hex(0xff8fb8), hex(0xffe08a), WHITE]), hex(0xeaf6ff), hex(0xff9a4a), hex(0x5ef0dc), neon_b, hex(0xe9dfc6)]));
                    if b == 3 || b == 4 {
                        let flick = if b == 4 { 0.5 + 0.5 * (sd(time * 260.0 + id * 60.0) * 5.0).clamp(0.0, 1.0) } else { 1.0 };
                        c.ellipse(bx, by, 0.3 * q, (if b == 4 { neon_b } else { hex(0x5ef0dc) }).o((0.14 + 0.06 * sd(time * 140.0 + id * 30.0)) * flick));
                    }
                    c.ellipse(bx, by, 0.055 * q, pk(b, [hex(0xf08a2e), hex(0x7ec8f0), hex(0xffe08a), hex(0xe8fffb), WHITE, hex(0x2a1e18)]));
                }
                2 => {
                    c.clip_rect(x - 0.5 * q, gy - 0.5 * q, q, 0.5 * q + 0.03 * cs, 0.0);
                    c.oval(x, gy + 0.02 * cs, 0.26 * q * 1.35, 0.26 * q * 0.7, pk(b, [hex(0x9aa0aa), WHITE, hex(0xd9a066), hex(0x54434c), hex(0x3d4760), hex(0xddd3ba)]));
                    c.oval(x + 0.1 * q, gy + 0.03 * cs, 0.2 * q * 1.2, 0.2 * q * 0.6, BLACK.o(0.12));
                    c.oval(x - 0.08 * q, gy - 0.05 * cs, 0.1 * q * 1.5, 0.1 * q * 0.6, WHITE.o(0.45));
                    c.unclip();
                }
                3 if b == 0 => {
                    //  a toadstool: a pale stem, a red cap with spots
                    c.rect(x - 0.045 * q, gy - 0.2 * q, 0.09 * q, 0.24 * q, 0.03 * q, hex(0xf6ead6));
                    c.fill(Pa::at(x, gy - 0.18 * q).m(-0.2 * q, 0.0).c(0.2 * q, 0.0, 0.0, -0.36 * q).z(), hex(0xe2483c));
                    c.ellipse(x - 0.07 * q, gy - 0.25 * q, 0.03 * q, WHITE);
                    c.ellipse(x + 0.06 * q, gy - 0.23 * q, 0.025 * q, WHITE);
                    c.ellipse(x + 0.01 * q, gy - 0.31 * q, 0.022 * q, WHITE);
                }
                3 if b == 1 || b == 3 || b == 5 => {
                    //  spikes: of ice, or of rock with a hot tip
                    for n in 0..3 {
                        let nf = n as f32 - 1.0;
                        let sx = x + nf * 0.15 * q;
                        let sh = (0.5 - 0.17 * nf.abs() - 0.08 * n as f32) * q;
                        let y = gy + 0.02 * cs;
                        c.fill(Pa::at(sx, y).m(-0.09 * q, 0.0).l(nf * 0.05 * q, -sh).l(0.09 * q, 0.0).z(), pk(b, [hex(0xcfeaff), hex(0xcfeaff), hex(0xcfeaff), hex(0x4a3640), hex(0xcfeaff), hex(0xe9dfc6)]));
                        c.fill(Pa::at(sx, y).m(-0.09 * q, 0.0).l(nf * 0.05 * q, -sh).l(-0.02 * q, 0.0).z(), WHITE.o(if b == 3 { 0.12 } else { 0.6 }));
                        if b == 3 {
                            c.ellipse(sx + nf * 0.05 * q, y - sh, 0.035 * q, k.lavh.o(0.6 + 0.3 * sd(time * 200.0 + n as f32 * 90.0)));
                        }
                    }
                }
                3 if b == 4 => {
                    //  in the city, a small sign on a post, lit
                    let nc = if (gr.id + d) % 2 == 0 { neon_a } else { neon_b };
                    c.line(x, gy + 0.02 * cs, x, gy - 0.3 * q, 2.0 * u, hex(0x8a93a3));
                    c.rectc(x, gy - 0.42 * q, 0.5 * q, 0.26 * q, 0.04 * q, hex(0x10131f));
                    c.rectc_stroke(x, gy - 0.42 * q, 0.5 * q, 0.26 * q, 0.04 * q, 1.6 * u, nc);
                    c.line(x - 0.15 * q, gy - 0.46 * q, x + 0.15 * q, gy - 0.46 * q, 1.6 * u, nc.o(0.5 + 0.5 * (sd(time * 300.0 + id * 70.0) * 4.0).clamp(0.0, 1.0)));
                    c.line(x - 0.15 * q, gy - 0.38 * q, x + 0.06 * q, gy - 0.38 * q, 1.6 * u, WHITE.o(0.7));
                }
                3 if b == 2 => {
                    //  a dry bush
                    for n in 0..7 {
                        let a = 200.0 + n as f32 * 23.0;
                        c.line(x, gy + 0.02 * cs, x + 0.3 * q * cd(a), gy + 0.34 * q * sd(a), 1.6 * u, hex(0x8a6a3a));
                        c.line(x + 0.18 * q * cd(a), gy + 0.2 * q * sd(a), x + 0.3 * q * cd(a + 12.0), gy + 0.3 * q * sd(a + 12.0), 1.2 * u, hex(0xa8854a));
                    }
                }
                4 => {
                    //  a fern, its fronds bowing (a bare twig in the snow; a thorn; a crystal that glows)
                    for n in 0..5 {
                        let nf = n as f32;
                        let a = 210.0 + 30.0 * nf + 4.0 * sd(time * 90.0 + id * 40.0 + nf * 50.0) * if b == 0 { 1.0 } else { 0.0 };
                        let l = (0.44 - 0.07 * (nf - 2.0).abs()) * q * pk(b, [1.0, 0.8, 0.7, 0.75, 0.9, 0.7]);
                        let col = pk(b, [mix(grass, BLACK, 0.12 + 0.08 * (n % 2) as f32), hex(0x8a7a70), hex(0x9a8a4a), mix(hex(0xff7ad0), hex(0xffd0f0), 0.3 * (n % 2) as f32), if n % 2 == 0 { neon_a } else { neon_b }, hex(0x6e5c48)]);
                        c.stroke(Pa::at(x, gy + 0.02 * cs).m(0.0, 0.0).c(l * cd(a), l * sd(a), 0.35 * l * cd(a), 1.05 * l * sd(a)), pk(b, [3.0, 1.8, 2.0, 4.5, 1.6, 2.2]) * u, col);
                    }
                    if b == 3 {
                        c.ellipse(x, gy - 0.15 * q, 0.36 * q, hex(0xff7ad0).o(0.12 + 0.05 * sd(time * 120.0 + id * 50.0)));
                    }
                }
                _ => {}
            }
        }
    }
    //  ledges
    for l in &g.plats {
        let land = g.biome(l.x) as usize;
        let lx = fx0 + (l.x - cam) * cs;
        let ly = fy0 + (10.0 - l.y) * cs + jy;
        //  one that slides: its rail, with a stop at each end
        if l.k == 1 {
            let rc = WHITE;
            let (ax, bx) = (fx0 + (l.a - cam) * cs, fx0 + (l.b - cam) * cs);
            c.line(ax, ly + 0.25 * cs, bx, ly + 0.25 * cs, 2.5 * u, rc.o(0.4));
            c.ellipse(ax, ly + 0.25 * cs, 0.08 * cs, rc.o(0.7));
            c.ellipse(bx, ly + 0.25 * cs, 0.08 * cs, rc.o(0.7));
        }
        c.ground(lx, ly - 0.4 * cs, l.w * cs, 1.4 * cs, [l.x, cs, land as f32, 1.0], [l.id as f32, 0.0, 0.0, 0.0], soils[land], tops[land]);
    }
}

/// What is in the way on the ground: pools of lava (beds of icicles over the ice), sprinklers, cushions, cactuses.
fn hazards(c: &mut Canvas, s: &Scene, g: &Game, k: &K) {
    let K { cs, u, fx0, fy0, jy, time, cam, .. } = *k;
    for z in &g.haz {
        let x = fx0 + (z.x - cam) * cs;
        let y = fy0 + (10.0 - z.y) * cs + jy;
        let id = z.id as f32;
        let b = z.b as usize;
        match z.k {
            1 if b == 1 => {
                //  over the ice: a bed of icicles standing up out of the snow, points up, each with a lit face, and a glint that comes and goes
                c.rect(x - 0.05 * cs, y - 0.07 * cs, z.w * cs + 0.1 * cs, 0.14 * cs, 0.07 * cs, WHITE);
                for n in 0..10 {
                    let nf = n as f32;
                    if 0.15 + 0.26 * nf < z.w - 0.1 {
                        let ix = x + (0.15 + 0.26 * nf) * cs;
                        let ih = (0.4 + 0.3 * rnd(nf * 3.0 + id)) * cs;
                        c.fill(Pa::at(ix, y).m(-0.14 * cs, 0.0).l(0.02 * cs, -ih).l(0.14 * cs, 0.0).z(), hex(0x9fd2f2));
                        c.fill(Pa::at(ix, y).m(-0.14 * cs, 0.0).l(0.02 * cs, -ih).l(-0.03 * cs, 0.0).z(), hex(0xeaf7ff));
                    }
                }
                c.ellipse(x + (0.3 + 0.4 * fract(id * 0.37)) * z.w * cs, y - 0.45 * cs, 0.05 * cs, WHITE.o((sd(time * 200.0 + id * 70.0) * 3.0 - 2.0).clamp(0.0, 1.0)));
            }
            1 => {
                //  a pool of lava, let into the ground: a dark scorched rim, the lava glowing in it with a brighter crust that drifts, bubbles that
                //  swell and burst, embers rising off it, and its light on the air above
                //  (in the city it is a vat of something lit, in the wasteland of something green)
                let hc = pk(b, [k.lavc, k.lavc, k.lavc, k.lavc, k.neon_a, hex(0xa6d63a)]);
                let hh = mix(hc, if b == 4 { WHITE } else { hex(0xfff2a0) }, 0.75);
                let w = z.w * cs;
                c.oval(x + w / 2.0, y, w * 0.62, w * 0.31, hc.o(0.13 + 0.05 * sd(time * 260.0 + id * 40.0)));
                c.rect(x - 0.08 * cs, y - 0.04 * cs, w + 0.16 * cs, 0.56 * cs, 0.2 * cs, hex(0x2a1512));
                c.rect(x, y - 0.04 * cs, w, 0.46 * cs, 0.16 * cs, mix(hc, hex(0x300400), 0.45));
                c.rect(x + 0.04 * cs, y - 0.04 * cs, w - 0.08 * cs, 0.3 * cs, 0.14 * cs, hc);
                for n in 0..3 {
                    let nf = n as f32;
                    let t = fract(time * 0.12 + nf * 0.37 + id * 0.21);
                    c.rect(x + (0.08 + 0.74 * t) * w, y + (0.02 + 0.07 * nf) * cs, 0.16 * w, 0.05 * cs, 0.025 * cs, hh.o(0.9 * (4.0 * t * (1.0 - t)).clamp(0.0, 1.0)));
                }
                for n in 0..3 {
                    let nf = n as f32;
                    let t = fract(time * (0.55 + 0.12 * nf) + nf * 0.4 + id * 0.17);
                    if t < 0.85 {
                        let r = (0.03 + 0.09 * t) * cs;
                        c.oval(x + (0.22 + 0.28 * nf) * w, y + 0.02 * cs, r, r * 0.8, hh.o(0.95));
                        c.ring(x + (0.22 + 0.28 * nf) * w, y + 0.02 * cs, r, r * 0.8, 1.2 * u, WHITE.o(0.5));
                    }
                }
                for n in 0..5 {
                    let nf = n as f32;
                    let t = fract(time * (0.5 + 0.07 * nf) + nf * 0.23 + id * 0.13);
                    c.ellipse(x + (0.12 + 0.19 * nf) * w + 0.06 * cs * sd(time * 300.0 + nf * 80.0), y - 0.05 * cs - 0.85 * cs * t, (0.04 - 0.02 * t) * cs, mix(hh, hc, t).o(1.0 - t));
                }
            }
            2 => {
                //  a sprinkler: a jet of water straight up, on and off (the game's clock), with a spit of drops before it comes
                let ph = md(g.clock + id * 0.37, 3.0);
                let lv = (ph / 0.15).clamp(0.0, 1.0) * ((1.3 - ph) / 0.15).clamp(0.0, 1.0);
                let h = 3.0 * cs * lv;
                if lv > 0.01 {
                    c.rect(x - 0.2 * cs, y - 0.16 * cs - h, 0.4 * cs, h, 0.2 * cs, k.watc.o(0.8));
                    c.rect(x - 0.07 * cs + 0.03 * cs * sd(time * 900.0), y - 0.16 * cs - h, 0.14 * cs, h, 0.07 * cs, WHITE.o(0.75));
                    for d in 0..6 {
                        let t = fract(time * 1.6 + d as f32 * 0.17);
                        c.ellipse(x + (d as f32 * 2.0 - 5.0) * 0.11 * cs * (0.4 + t), y - 0.16 * cs - h + (1.4 * t * t - 0.25 * t) * cs, 0.05 * cs, k.watc.o(0.9 * (1.0 - t) * lv));
                    }
                    c.oval(x, y - 0.16 * cs - h, 0.3 * cs, 0.15 * cs, WHITE.o(0.55));
                }
                if ph > 2.3 {
                    for d in 0..3 {
                        let t = fract(time * 3.0 + d as f32 * 0.33);
                        c.ellipse(x + (d as f32 - 1.0) * 0.1 * cs, y - 0.22 * cs - 0.3 * cs * t, 0.035 * cs, k.watc.o(1.0 - t));
                    }
                }
                c.rectc(x, y - 0.02 * cs, 0.6 * cs, 0.14 * cs, 0.05 * cs, hex(0x5a6270));
                c.rectc(x, y - 0.12 * cs, 0.3 * cs, 0.2 * cs, 0.06 * cs, hex(0x8a93a3));
                c.rectc(x, y - 0.21 * cs, 0.2 * cs, 0.07 * cs, 0.03 * cs, if ph > 2.3 || lv > 0.01 { hex(0xff4d5e) } else { hex(0x2b313c) });
            }
            3 => {
                //  a cushion: land on it and it throws her high. Two arrows over it say so.
                let q = if g.bid == z.id { (s.bng.x * 0.05).clamp(-0.5, 0.6) } else { 0.0 };
                c.push_scale(x, y, 1.0 + 0.5 * q, 1.0 - q);
                c.oval(x, y - 0.2 * cs, 0.62 * cs, 0.62 * cs * 0.36, mix(k.cushc, BLACK, 0.3));
                c.oval(x, y - 0.27 * cs, 0.6 * cs, 0.6 * cs * 0.36, k.cushc);
                c.oval(x - 0.15 * cs, y - 0.35 * cs, 0.3 * cs, 0.3 * cs * 0.25, WHITE.o(0.35));
                for t in 0..5 {
                    let tf = t as f32 - 2.0;
                    c.line(x + tf * 0.2 * cs, y - 0.44 * cs + 0.03 * cs * tf.abs(), x + tf * 0.25 * cs, y - 0.1 * cs - 0.03 * cs * tf.abs(), 1.4 * u, mix(k.cushc, BLACK, 0.35).o(0.6));
                }
                c.oval(x, y - 0.3 * cs, 0.07 * cs, 0.07 * cs * 0.6, hex(0xffe08a));
                c.pop();
                for n in 0..2 {
                    let nf = n as f32;
                    c.stroke(Pa::at(x, y - (0.85 + 0.3 * nf) * cs - 0.08 * cs * sd(time * 300.0)).m(-0.14 * cs, 0.1 * cs).l(0.0, -0.04 * cs).l(0.14 * cs, 0.1 * cs), 3.0 * u, WHITE.o(0.75 - 0.3 * nf));
                }
            }
            _ => {}
        }
    }
    //  a cactus, in the desert: a ribbed trunk with two arms, spines, and a flower. Not to be landed on.
    for z in g.haz.iter().filter(|z| z.k == 4) {
        let x = fx0 + (z.x - cam) * cs;
        let y = fy0 + (10.0 - z.y) * cs + jy;
        let cc = if z.b == 5 { hex(0xa39880) } else { k.cacc }; //  (dead and grey, in the wasteland)
        let cdk = mix(cc, BLACK, 0.3);
        for a in 0..2 {
            let sgn = a as f32 * 2.0 - 1.0;
            let ay = y - (0.62 + 0.2 * a as f32) * cs;
            c.stroke(Pa::at(x, ay).m(0.0, 0.0).l(sgn * 0.34 * cs, 0.0).l(sgn * 0.34 * cs, -0.34 * cs), 0.2 * cs, cc);
            c.ellipse(x + sgn * 0.34 * cs, ay - 0.34 * cs, 0.1 * cs, cc);
        }
        c.rectc(x, y - 0.66 * cs, 0.36 * cs, 1.36 * cs, 0.18 * cs, cc);
        c.rectc(x + 0.09 * cs, y - 0.64 * cs, 0.14 * cs, 1.2 * cs, 0.07 * cs, BLACK.o(0.14));
        c.rectc(x - 0.07 * cs, y - 0.66 * cs, 0.035 * cs, 1.14 * cs, 0.017 * cs, cdk.o(0.6));
        c.rectc(x + 0.04 * cs, y - 0.66 * cs, 0.035 * cs, 1.18 * cs, 0.017 * cs, cdk.o(0.6));
        for t in 0..8 {
            let sgn = (t % 2) as f32 * 2.0 - 1.0;
            let tf = t as f32;
            c.line(x + sgn * 0.17 * cs, y - (0.16 + 0.14 * tf) * cs, x + sgn * 0.27 * cs, y - (0.2 + 0.14 * tf) * cs, 1.3 * u, WHITE.o(0.85));
        }
        for f in 0..5 {
            let a = f as f32 * 72.0;
            c.ellipse(x + 0.07 * cs * cd(a), y - 1.38 * cs + 0.07 * cs * sd(a), 0.055 * cs, hex(0xff7aa8));
        }
        c.ellipse(x, y - 1.38 * cs, 0.04 * cs, hex(0xffd84a));
    }
}

/// Fish, bobbing, and the things to pick up, each in a bubble that breathes.
fn pickups(c: &mut Canvas, g: &Game, k: &K) {
    let K { cs, u, fx0, fy0, jy, time, cam, .. } = *k;
    for f in &g.fish {
        let id = f.id as f32;
        let (x, y) = (fx0 + (f.x - cam) * cs, fy0 + (10.0 - f.y) * cs + jy);
        fish(c, k, x, y + 0.08 * cs * sd(time * 200.0 + id * 67.0), 0.3 * cs, if f.g { k.goldc } else { k.fishc }, time * 420.0 + id * 67.0);
        if f.g {
            c.ellipse(x, y, 0.6 * cs, k.goldc.o(0.16 + 0.1 * sd(time * 300.0)));
        }
    }
    for it in &g.items {
        let id = it.id as f32;
        let x = fx0 + (it.x - cam) * cs;
        let y = fy0 + (10.0 - it.y) * cs + jy + 0.07 * cs * sd(time * 160.0 + id * 50.0);
        c.ellipse(x, y, (0.62 + 0.04 * sd(time * 300.0)) * cs, (if it.k == 3 { hex(0x6fb7e8) } else if it.k == 2 { k.goldc } else { k.nipc }).o(0.22));
        c.ellipse(x, y, 0.52 * cs, WHITE.o(0.22));
        c.ring(x, y, 0.52 * cs, 0.52 * cs, 1.6 * u, WHITE.o(0.75));
        c.oval(x - 0.2 * cs, y - 0.26 * cs, 0.15 * cs, 0.07 * cs, WHITE.o(0.7));
        match it.k {
            2 => {
                c.push_rot(x, y, 12.0 * sd(time * 200.0));
                star_face(c, k, x, y + 0.02 * cs, 0.36 * cs);
                c.pop();
            }
            3 => {
                c.push_rot(x, y, 8.0 * sd(time * 240.0));
                shark_icon(c, k, x + 0.03 * cs, y, 0.36 * cs);
                c.pop();
            }
            _ => nip(c, k, x, y - 0.06 * cs, 0.36 * cs),
        }
    }
}

/// A critter, dressed for the land it was born in. Over the ice: white and pale blue, snow on it. In the desert: the colour of sand, the
/// cucumber a cactus with spines. In the cave: burnt black, cracked, and lit from inside. In the city: dark, with neon on it (the vacuum is at
/// home there, and as it always is). In the wasteland they are their own bones: sockets, teeth, ribs, a spine.
fn critter(c: &mut Canvas, g: &Game, k: &K, i: usize, e: &crate::game::Foe) {
    let K { cs, u, fx0, fy0, jy, dk, time, cam, .. } = *k;
    let x = fx0 + (e.x - cam) * cs;
    let y = fy0 + (10.0 - e.y) * cs + jy;
    let w = sd(time * 420.0 + i as f32 * 90.0);
    let l = e.land as usize;
    let bones = l == 5;
    let ed = e.dir;
    let es = e.dead.map_or(0.0, |d| (d / 0.12).min(1.0));
    let lit = pk(l, [WHITE, WHITE, hex(0xe9cf9a), hex(0xff7a2a), k.neon_a, WHITE]); // what is laid on it: snow, sand, fire, neon
    let socket = hex(0x2a1e18);
    match e.k {
        1 => {
            //  a dust bunny: a ball of grey fluff with two floppy ears of it, loose hairs, a scowl with two teeth, quick feet, and motes of dust
            //  left behind it
            let bc = pk(l, [k.bunc, hex(0xeef4fb), hex(0xc9a877), hex(0x3b2c2c), hex(0x3a2466), hex(0xe9dfc6)]);
            let bd = pk(l, [k.bund, hex(0xb9cbe0), hex(0x9a7a50), hex(0x241a1a), hex(0x24143f), hex(0xa8997c)]);
            let by = y - 0.47 * cs - 0.02 * cs * w.abs();
            if es < 0.01 {
                for m in 0..3 {
                    let mf = m as f32;
                    let t = fract(time * 1.3 + mf * 0.4);
                    c.ellipse(x - ed * (0.55 + 0.22 * mf + 0.1 * t) * cs, y - (0.1 + 0.16 * mf * t) * cs, (0.07 - 0.015 * mf) * cs, bc.o(0.5 * (1.0 - t)));
                }
            }
            c.push_scale(x, y, 1.0 + 0.4 * es, 1.0 - 0.8 * es);
            c.oval(x - 0.18 * cs + 0.07 * cs * w, y - 0.05 * cs, 0.15 * cs, 0.08 * cs, dk);
            c.oval(x + 0.18 * cs - 0.07 * cs * w, y - 0.05 * cs, 0.15 * cs, 0.08 * cs, dk);
            //  the ears, flopping as it goes
            for n in 0..2 {
                let sg = n as f32 * 2.0 - 1.0;
                let bx = x + sg * 0.2 * cs - 0.05 * cs * ed;
                let bt = sg * 0.1 * cs + 0.04 * cs * w;
                c.stroke(Pa::at(bx, by - 0.3 * cs).m(0.0, 0.0).c(bt * 1.6, -0.42 * cs, bt * 0.2, -0.3 * cs), 0.2 * cs, bd);
                c.stroke(Pa::at(bx, by - 0.3 * cs).m(0.0, 0.0).c(bt * 1.6, -0.42 * cs, bt * 0.2, -0.3 * cs), 0.2 * cs - 2.0, bc);
                if !bones {
                    c.stroke(Pa::at(bx, by - 0.3 * cs).m(0.0, -0.06 * cs).c(bt * 1.4, -0.36 * cs, bt * 0.2, -0.26 * cs), 0.07 * cs, hex(0xff9bb3).o(0.55));
                }
            }
            //  loose hairs, then the fluff: a darker ring of tufts behind a lighter one
            for b in 0..6 {
                let a = b as f32 * 60.0;
                c.line(x + 0.36 * cs * cd(a + 12.0), by + 0.36 * cs * sd(a + 12.0), x + (0.56 + 0.04 * w) * cs * cd(a + 22.0), by + (0.56 + 0.04 * w) * cs * sd(a + 22.0), 1.4 * u, bd);
            }
            for b in 0..11 {
                let a = b as f32 * 32.7;
                c.ellipse(x + 0.4 * cs * cd(a), by + 0.38 * cs * sd(a), 0.13 * cs, bd);
            }
            for b in 0..9 {
                let a = b as f32 * 40.0 + 15.0;
                c.ellipse(x + 0.33 * cs * cd(a), by + 0.31 * cs * sd(a), 0.15 * cs, bc);
            }
            c.ellipse(x, by, 0.38 * cs, bc);
            c.oval(x - 0.13 * cs, by - 0.2 * cs, 0.16 * cs * 1.3, 0.16 * cs * 0.6, WHITE.o(0.3));
            for b in 0..5 {
                let bf = b as f32;
                c.stroke(Pa::at(x + (rnd(bf + 50.0) - 0.5) * 0.5 * cs, by + (0.12 + 0.2 * rnd(bf + 60.0)) * cs).m(-0.04 * cs, 0.0).c(0.04 * cs, 0.0, 0.0, 0.05 * cs), 1.2 * u, bd.o(0.7));
            }
            //  the face
            for n in 0..2 {
                let sg = n as f32 * 2.0 - 1.0;
                let bx = x + sg * 0.15 * cs + 0.06 * cs * ed;
                c.oval(bx, by - 0.03 * cs, 0.1 * cs, 0.125 * cs, WHITE);
                c.ring(bx, by - 0.03 * cs, 0.1 * cs, 0.125 * cs, 1.4 * u, DARK);
                c.ellipse(bx + 0.03 * cs * ed, by - 0.01 * cs, 0.052 * cs, DARK);
                c.ellipse(bx + 0.03 * cs * ed + 0.018 * cs, by - 0.03 * cs, 0.018 * cs, WHITE);
                c.line(bx + sg * 0.13 * cs, by - 0.24 * cs, bx - sg * 0.09 * cs, by - 0.12 * cs, 3.2 * u, DARK);
                if !bones {
                    c.oval(bx + sg * 0.1 * cs, by + 0.11 * cs, 0.065 * cs, 0.04 * cs, hex(0xff8fc0).o(0.55));
                }
            }
            c.stroke(Pa::at(x + 0.06 * cs * ed, by + 0.17 * cs).m(-0.1 * cs, 0.03 * cs).c(0.1 * cs, 0.03 * cs, 0.0, -0.07 * cs), 2.2 * u, DARK);
            c.rectc(x + 0.06 * cs * ed - 0.03 * cs, by + 0.185 * cs, 0.04 * cs, 0.05 * cs, 0.01 * cs, WHITE);
            c.rectc(x + 0.06 * cs * ed + 0.03 * cs, by + 0.185 * cs, 0.04 * cs, 0.05 * cs, 0.01 * cs, WHITE);
            //  snow on its head (the ice); a crack with fire in it (the cave); a ring of neon round it (the city)
            if l == 1 {
                c.oval(x, by - 0.36 * cs, 0.3 * cs, 0.11 * cs, WHITE);
            }
            if l == 3 {
                c.stroke(Pa::at(x - 0.2 * cs, by + 0.05 * cs).m(0.0, -0.12 * cs).l(-0.07 * cs, 0.0).l(0.02 * cs, 0.1 * cs).l(-0.05 * cs, 0.24 * cs), 0.045 * cs, lit.o(0.7 + 0.3 * w));
            }
            if l == 4 {
                c.ring(x, by, 0.47 * cs, 0.47 * cs, 0.045 * cs, lit.o(0.6 + 0.3 * w));
            }
            //  its skull: dark sockets with a coal in each, a hole for a nose, a row of teeth, a crack
            if bones {
                for n in 0..2 {
                    let sg = n as f32 * 2.0 - 1.0;
                    c.oval(x + sg * 0.15 * cs + 0.06 * cs * ed, by - 0.03 * cs, 0.125 * cs, 0.15 * cs, socket);
                    c.ellipse(x + sg * 0.15 * cs + 0.09 * cs * ed, by - 0.02 * cs, 0.035 * cs, hex(0xff5a3a).o(0.7 + 0.3 * w));
                }
                let fx = x + 0.06 * cs * ed;
                c.fill(Pa::at(fx, by + 0.1 * cs).m(0.0, -0.04 * cs).l(0.035 * cs, 0.03 * cs).l(-0.035 * cs, 0.03 * cs).z(), socket);
                c.rectc(fx, by + 0.215 * cs, 0.3 * cs, 0.09 * cs, 0.02 * cs, hex(0xf6efdc));
                for n in 0..4 {
                    let nx = fx + (n as f32 - 1.5) * 0.06 * cs;
                    c.line(nx, by + 0.17 * cs, nx, by + 0.26 * cs, 1.2 * u, socket);
                }
                c.stroke(Pa::at(x - 0.1 * cs, by - 0.36 * cs).m(0.0, 0.0).l(0.05 * cs, 0.08 * cs).l(-0.01 * cs, 0.13 * cs).l(0.05 * cs, 0.19 * cs), 1.3 * u, hex(0x7a6a54));
            }
            c.pop();
        }
        2 => {
            //  a robot vacuum: a low puck with a rubber bumper, a dark visor with two red eyes that scowl, a turret that scans, a spinning brush out
            //  in front, lights on its lid, and treaded wheels
            let vc = pk(l, [k.vacc, hex(0x9fc4e0), hex(0xc9a877), hex(0x3b2c2c), k.vacc, hex(0xe3d8bd)]);
            let vd = pk(l, [k.vacd, hex(0x6f97b8), hex(0x9a7a50), hex(0x241a1a), k.vacd, hex(0xa8997c)]);
            let vy = y - 0.07 * cs - 0.008 * cs * w;
            c.push_scale(x, y, 1.0 + 0.3 * es, 1.0 - 0.8 * es);
            //  the brush, spinning ahead of it
            for b in 0..3 {
                let a = time * 900.0 + b as f32 * 120.0;
                c.line(x + 0.56 * cs * ed, y - 0.06 * cs, x + 0.56 * cs * ed + 0.16 * cs * cd(a), y - 0.06 * cs + 0.05 * cs * sd(a), 2.0 * u, hex(0xffd84a));
            }
            //  the wheels
            for n in 0..2 {
                let wx = x + (n as f32 * 2.0 - 1.0) * 0.3 * cs;
                c.ellipse(wx, y - 0.1 * cs, 0.1 * cs, DARK);
                c.ellipse(wx, y - 0.1 * cs, 0.045 * cs, hex(0x8a8f9c));
                c.line(wx, y - 0.1 * cs, wx + 0.09 * cs * cd(time * 700.0 * ed), y - 0.1 * cs + 0.09 * cs * sd(time * 700.0 * ed), 1.4 * u, hex(0x8a8f9c));
            }
            //  the turret on its lid, and its light
            c.rectc(x - 0.08 * cs * ed, vy - 0.47 * cs, 0.3 * cs, 0.14 * cs, 0.05 * cs, vd);
            c.rectc(x - 0.08 * cs * ed + 0.09 * cs * sd(time * 240.0), vy - 0.475 * cs, 0.07 * cs, 0.05 * cs, 0.02 * cs, hex(0x7ee7ff));
            //  the body: its lid, a lighter band, the bumper round its foot
            c.rectc(x, vy - 0.22 * cs, 1.08 * cs, 0.42 * cs, 0.19 * cs, vc);
            c.rectc(x, vy - 0.33 * cs, 0.8 * cs, 0.08 * cs, 0.04 * cs, WHITE.o(0.28));
            c.rectc(x, vy - 0.09 * cs, 1.08 * cs, 0.16 * cs, 0.08 * cs, vd);
            c.rectc(x, vy - 0.105 * cs, 0.98 * cs, 0.03 * cs, 0.015 * cs, WHITE.o(0.18));
            //  snow or sand lying on its lid (the ice, the desert); a seam of fire round its foot (the cave)
            if l == 1 || l == 2 {
                c.oval(x - 0.1 * cs * ed, vy - 0.42 * cs, 0.45 * cs, 0.09 * cs, lit);
            }
            if l == 3 {
                c.rectc(x, vy - 0.09 * cs, cs, 0.045 * cs, 0.02 * cs, lit.o(0.7 + 0.3 * w));
            }
            //  its bones: ribs over its back
            if bones {
                for n in 0..5 {
                    let nf = n as f32 - 2.0;
                    c.line(x + nf * 0.17 * cs, vy - 0.41 * cs, x + nf * 0.19 * cs, vy - 0.17 * cs, 0.045 * cs, hex(0x7a6a54).o(0.7));
                }
            }
            //  the lights at its back: one green, one amber that blinks
            c.ellipse(x - 0.34 * cs * ed, vy - 0.27 * cs, 0.028 * cs, hex(0x63e6a0));
            c.ellipse(x - 0.25 * cs * ed, vy - 0.27 * cs, 0.028 * cs, hex(0xffb86b).o(0.35 + 0.65 * (w * 8.0).clamp(0.0, 1.0)));
            //  the visor, and the eyes in it
            c.rectc(x + 0.2 * cs * ed, vy - 0.245 * cs, 0.56 * cs, 0.17 * cs, 0.08 * cs, hex(0x10131a));
            c.rectc(x + 0.2 * cs * ed, vy - 0.29 * cs, 0.46 * cs, 0.03 * cs, 0.015 * cs, WHITE.o(0.14));
            for n in 0..2 {
                let sg = n as f32 * 2.0 - 1.0;
                let ex = x + (0.2 + sg * 0.12) * cs * ed;
                let inn = sg * ed; // 1: its left side is the one next to the other eye (the low one: a scowl)
                c.ellipse(ex, vy - 0.235 * cs, 0.1 * cs, hex(0xff4d5e).o(0.16 + 0.1 * w));
                c.fill(Pa::at(ex, vy - 0.235 * cs).m(-0.06 * cs, (-0.033 + 0.024 * inn) * cs).l(0.06 * cs, (-0.033 - 0.024 * inn) * cs).l(0.06 * cs, 0.045 * cs).l(-0.06 * cs, 0.045 * cs).z(), hex(0xff4d5e));
            }
            c.pop();
        }
        _ => {
            //  a cucumber, as tall as a cat is brave: warts down its sides, pale stripes, a flower on its head, a scowl with one fang, and its eyes
            //  on Peek. It hops on the spot (`ed` says how fast it is going, 0 to 1: it is long on its way up and down), and a cat keeps clear of it.
            let cc = pk(l, [k.cucc, hex(0xa8d8f0), hex(0x5f9a4a), hex(0x3b2c2c), hex(0x2a1a55), hex(0xe9dfc6)]);
            let cdk = pk(l, [k.cucd, hex(0x78b0d0), hex(0x3f7032), hex(0x241a1a), hex(0x1a0f38), hex(0xa8997c)]);
            let cy = y - 0.06 * cs;
            let dx = g.p.x - e.x;
            let lk = 0.035 * cs * if dx > 0.0 { 1.0 } else if dx < 0.0 { -1.0 } else { 0.0 };
            c.push_scale(x, y, (1.0 - 0.08 * ed) * (1.0 + 0.4 * es), (1.0 + 0.12 * ed) * (1.0 - 0.8 * es));
            //  two small feet, and the warts that stick out past its sides
            c.oval(x - 0.18 * cs, y - 0.05 * cs, 0.15 * cs, 0.08 * cs, cdk);
            c.oval(x + 0.18 * cs, y - 0.05 * cs, 0.15 * cs, 0.08 * cs, cdk);
            for n in 0..8 {
                let (wx, wy) = (x + ((n % 2) as f32 * 2.0 - 1.0) * 0.385 * cs, cy - (0.3 + 0.17 * n as f32) * cs);
                c.ellipse(wx, wy, 0.065 * cs, cc);
            }
            //  the stalk and its flower
            c.rectc(x, cy - 1.74 * cs, 0.11 * cs, 0.2 * cs, 0.04 * cs, cdk);
            for f in 0..5 {
                let a = f as f32 * 72.0 + 18.0;
                c.ellipse(x + 0.02 * cs + 0.1 * cs * cd(a), cy - 1.88 * cs + 0.1 * cs * sd(a), 0.075 * cs, pk(l, [hex(0xffd84a), WHITE, hex(0xff7ab0), hex(0xff7a2a), k.neon_b, hex(0x8a7a66)]));
            }
            c.ellipse(x + 0.02 * cs, cy - 1.88 * cs, 0.06 * cs, hex(0xf08a2e));
            //  the body: darker down one side, pale stripes along it, and darker bumps
            c.rectc(x, cy - 0.85 * cs, 0.8 * cs, 1.7 * cs, 0.4 * cs, cc);
            c.rectc(x + 0.2 * cs, cy - 0.83 * cs, 0.34 * cs, 1.52 * cs, 0.17 * cs, BLACK.o(0.13));
            c.rectc(x - 0.22 * cs, cy - 0.85 * cs, 0.07 * cs, 1.3 * cs, 0.035 * cs, WHITE.o(0.3));
            c.rectc(x - 0.04 * cs, cy - 0.85 * cs, 0.05 * cs, 1.46 * cs, 0.025 * cs, WHITE.o(0.16));
            c.rectc(x + 0.14 * cs, cy - 0.85 * cs, 0.05 * cs, 1.36 * cs, 0.025 * cs, WHITE.o(0.12));
            //  a cactus's spines (the desert); a crack with fire in it (the cave); a strip of neon down it (the city)
            if l == 2 {
                for n in 0..8 {
                    let sg = (n % 2) as f32 * 2.0 - 1.0;
                    c.line(x + sg * 0.4 * cs, cy - (0.3 + 0.17 * n as f32) * cs, x + sg * 0.56 * cs, cy - (0.34 + 0.17 * n as f32) * cs, 1.3 * u, hex(0xf6efdc));
                }
            }
            if l == 3 {
                c.stroke(Pa::at(x - 0.2 * cs, cy - 0.2 * cs).m(0.0, 0.0).l(0.08 * cs, -0.14 * cs).l(-0.03 * cs, -0.28 * cs).l(0.07 * cs, -0.42 * cs), 0.045 * cs, lit.o(0.7 + 0.3 * w));
            }
            if l == 4 {
                c.rectc(x - 0.22 * cs, cy - 0.85 * cs, 0.06 * cs, 1.3 * cs, 0.03 * cs, hex(0x7dff5a).o(0.6 + 0.3 * w));
            }
            //  its bones: the joints of a spine across it, below its face and above
            if bones {
                for n in 0..6 {
                    let yy = cy - (0.2 + 0.16 * n as f32 + if n > 2 { 0.72 } else { 0.0 }) * cs;
                    c.line(x - 0.36 * cs, yy, x + 0.36 * cs, yy, 0.04 * cs, hex(0x7a6a54).o(0.65));
                }
            }
            for n in 0..9 {
                let nf = n as f32;
                c.ellipse(x + (rnd(nf * 2.0 + 11.0) - 0.5) * 0.52 * cs, cy - (0.14 + 0.62 * rnd(nf * 2.0 + 12.0) + if n > 5 { 0.95 } else { 0.0 }) * cs, (0.028 + 0.02 * rnd(nf + 30.0)) * cs, cdk.o(0.75));
            }
            c.push_rot(x - 0.2 * cs, cy - 1.5 * cs, -35.0);
            c.rectc(x - 0.2 * cs, cy - 1.5 * cs, 0.16 * cs, 0.09 * cs, 0.045 * cs, WHITE.o(0.4));
            c.pop();
            //  the face: wide eyes that follow Peek under heavy brows, dark cheeks, and a scowl with a fang
            for n in 0..2 {
                let sg = n as f32 * 2.0 - 1.0;
                let ex = x + sg * 0.17 * cs;
                c.oval(ex, cy - 1.12 * cs, 0.115 * cs, 0.138 * cs, WHITE);
                c.ring(ex, cy - 1.12 * cs, 0.115 * cs, 0.138 * cs, 1.6 * u, DARK);
                c.ellipse(ex + lk, cy - 1.1 * cs, 0.06 * cs, DARK);
                c.ellipse(ex + lk + 0.02 * cs, cy - 1.125 * cs, 0.02 * cs, WHITE);
                c.line(ex + sg * 0.15 * cs, cy - 1.34 * cs, ex - sg * 0.1 * cs, cy - 1.2 * cs, 3.4 * u, DARK);
                c.oval(x + sg * 0.27 * cs, cy - 0.93 * cs, 0.078 * cs, 0.048 * cs, cdk.o(0.6));
            }
            c.stroke(Pa::at(x, cy - 0.84 * cs).m(-0.14 * cs, 0.05 * cs).c(0.14 * cs, 0.05 * cs, 0.0, -0.11 * cs), 2.8 * u, DARK);
            c.fill(Pa::at(x + 0.06 * cs, cy - 0.845 * cs).m(-0.035 * cs, 0.0).l(0.035 * cs, 0.01 * cs).l(0.005 * cs, 0.085 * cs).z(), WHITE);
            c.pop();
        }
    }
}

/// Peek, as a pixel-art cat girl: one picture of her sheet (peek.png, drawn by make_sprites.py: five poses across, and down it her face as it is,
/// happy and hurt, then as a shark and as a shark biting, then the same five facing left). A tile and a half tall, standing on her feet; long as
/// she leaves the ground and flat as she lands, and blinking while nothing can hurt her. Then, as a shark, her bite.
fn peek(c: &mut Canvas, s: &Scene, g: &Game, k: &K) {
    let K { cs, u, fx0, fy0, jy, time, cam, .. } = *k;
    let p = &g.p;
    let bg = s.bg.x;
    let ph = 1.5 * cs * (1.0 + 0.5 * bg.clamp(-0.3, 1.4));
    let pw = ph * 32.0 / 44.0;
    let px = fx0 + (p.x - cam) * cs;
    let fy = fy0 + (10.0 - p.y) * cs + jy + ph / 44.0;
    let sq = (s.lsq.x * 0.05).clamp(-0.25, 0.3);
    let (shark, inv, over) = (p.shark > 0.0, p.inv > 0.0, g.state == OVER);
    let face = if shark && !over { if p.bite > 0.0 { 4 } else { 3 } } else if inv || over { 2 } else if s.joy.x > 0.2 { 1 } else { 0 };
    //  with a star: a glow in all its colours behind her (it flickers as the star runs out), and sparks
    let sk = s.sk.x.clamp(0.0, 1.0);
    c.ellipse(px, fy - ph * 0.5, ph * 0.62, k.rain.o(0.34 * sk * if g.start() < 0.25 { 0.5 + 0.5 * sd(time * 1400.0) } else { 1.0 }));
    c.ellipse(px, fy - ph * 0.5, ph * 0.44, WHITE.o(0.3 * sk));
    let chp = s.chp.x;
    c.push_scale(px, fy, (1.0 + sq) * (1.0 + 0.14 * chp), (1.0 - sq) * (1.0 + 0.14 * chp));
    //  Her sheet leaves 10 of its 66 rows empty over her ears (her body is drawn small under a big head), so the picture is drawn that much
    //  bigger, from her feet: she stands as tall as she did
    let (iw, ih) = (pw * 66.0 / 56.0, ph * 66.0 / 56.0);
    let (col, row) = (g.pose() as f32, (face + if p.dir < 0.0 { 5 } else { 0 }) as f32);
    c.image(px - iw / 2.0, fy - ih, iw, ih, [col / 5.0, row / 10.0, (col + 1.0) / 5.0, (row + 1.0) / 10.0], if inv && g.state == PLAY { 0.6 + 0.4 * sd(time * 1500.0) } else { 1.0 });
    c.pop();

    //  a bite: a shark's head comes out ahead of her, opens wide, snaps shut with a shudder, and goes. `t` runs 0 to 1 through it; its jaws
    //  turn about the hinge at the back of its mouth.
    let t = g.bt();
    if t >= 0.999 {
        return;
    }
    let pdir = p.dir;
    let o = (t / 0.3).clamp(0.0, 1.0) * ((0.58 - t) / 0.08).clamp(0.0, 1.0);
    let e = (t / 0.28).clamp(0.0, 1.0) - 0.6 * ((t - 0.72) / 0.28).clamp(0.0, 1.0);
    let q = 1.05 * cs * (1.0 + 0.3 * bg.clamp(0.0, 1.0));
    let w = pdir * q;
    let x = px + pdir * (0.1 + 0.8 * e) * cs + if t > 0.56 && t < 0.7 { 0.05 * cs * sd(time * 5000.0) } else { 0.0 };
    let y = fy - ph * 0.52;
    let sc = hex(0x6f93b5);
    let sdk = mix(sc, BLACK, 0.34);
    let line = mix(sdk, BLACK, 0.3);
    c.push_alpha((t * 14.0).clamp(0.0, 1.0) * ((1.0 - t) * 7.0).clamp(0.0, 1.0));
    //  down its throat, and its tongue
    let tr = 0.6 * q * (o + 0.1).clamp(0.0, 1.0);
    c.oval(x + 0.2 * w, y + 0.06 * q, tr * 1.3, tr * 0.85, hex(0x5c0c20));
    c.ellipse(x + 0.1 * w, y + 0.06 * q, 0.3 * q * o, hex(0x2a0410));
    c.oval(x + 0.35 * w, y + 0.3 * q * o, 0.3 * q * o * 1.5, 0.3 * q * o * 0.55, hex(0xe8627e));
    //  its lower jaw: pale, a rim of gum, and teeth standing up
    c.push_rot(x - 0.5 * w, y, pdir * 36.0 * o);
    c.fill(Pa::at(x, y).m(-0.55 * w, 0.02 * q).l(0.92 * w, 0.16 * q).c(0.45 * w, 0.52 * q, 0.98 * w, 0.48 * q).c(-0.62 * w, 0.34 * q, -0.1 * w, 0.64 * q).z(), hex(0xe9f0f6));
    c.fill(Pa::at(x, y).m(-0.62 * w, 0.34 * q).c(0.45 * w, 0.52 * q, -0.1 * w, 0.64 * q).c(-0.5 * w, 0.2 * q, -0.05 * w, 0.46 * q).z(), sc.o(0.55));
    c.stroke(Pa::at(x, y).m(-0.55 * w, 0.02 * q).l(0.92 * w, 0.16 * q).c(0.45 * w, 0.52 * q, 0.98 * w, 0.48 * q).c(-0.62 * w, 0.34 * q, -0.1 * w, 0.64 * q), 2.0 * u, line);
    c.stroke(Pa::at(x, y).m(-0.2 * w, 0.1 * q).l(0.9 * w, 0.17 * q), 0.07 * q, hex(0xb03a52));
    for n in 0..6 {
        let x0 = 0.06 + 0.135 * n as f32;
        c.fill(Pa::at(x, y).m(x0 * w, 0.16 * q).l((x0 + 0.12) * w, 0.16 * q).l((x0 + 0.05) * w, if n % 2 == 0 { -0.03 } else { 0.01 } * q).z(), WHITE);
    }
    c.pop();
    //  its head: a fin behind, the snout, a darker back and a pale underside, gum and teeth, gills, a nostril, and an eye that means it
    c.push_rot(x - 0.5 * w, y, -pdir * 27.0 * o);
    c.fill(Pa::at(x, y).m(-0.5 * w, -0.5 * q).l(-0.86 * w, -1.18 * q).c(0.02 * w, -0.72 * q, -0.3 * w, -0.98 * q).z(), sdk);
    c.fill(Pa::at(x, y).m(-0.55 * w, 0.02 * q).l(-0.64 * w, -0.5 * q).c(1.3 * w, -0.1 * q, 0.45 * w, -0.98 * q).c(1.02 * w, 0.12 * q, 1.38 * w, 0.08 * q).l(-0.3 * w, 0.1 * q).z(), sc);
    c.fill(Pa::at(x, y).m(-0.64 * w, -0.5 * q).c(1.3 * w, -0.1 * q, 0.45 * w, -0.98 * q).c(-0.6 * w, -0.3 * q, 0.4 * w, -0.62 * q).z(), sdk.o(0.5));
    c.fill(Pa::at(x, y).m(-0.3 * w, 0.1 * q).l(1.02 * w, 0.12 * q).c(1.26 * w, -0.02 * q, 1.32 * w, 0.1 * q).c(0.0, -0.05 * q, 0.7 * w, 0.02 * q).z(), hex(0xf4f8fb));
    c.stroke(Pa::at(x, y).m(-0.55 * w, 0.02 * q).l(-0.64 * w, -0.5 * q).c(1.3 * w, -0.1 * q, 0.45 * w, -0.98 * q).c(1.02 * w, 0.12 * q, 1.38 * w, 0.08 * q).l(-0.3 * w, 0.1 * q), 2.0 * u, line);
    c.stroke(Pa::at(x, y).m(-0.25 * w, 0.1 * q).l(1.0 * w, 0.115 * q), 0.07 * q, hex(0xb03a52));
    for n in 0..7 {
        let x0 = 0.14 * n as f32;
        c.fill(Pa::at(x, y).m(x0 * w, 0.1 * q).l((x0 + 0.13) * w, 0.1 * q).l((x0 + 0.075) * w, if n % 2 == 0 { 0.3 } else { 0.25 } * q).z(), WHITE);
    }
    for n in 0..3 {
        let nf = n as f32;
        c.line(x + (-0.16 - 0.12 * nf) * w, y - 0.42 * q, x + (-0.22 - 0.12 * nf) * w, y - 0.1 * q, 1.8 * u, sdk);
    }
    c.ellipse(x + 1.12 * w, y - 0.13 * q, 0.026 * q, DARK);
    c.ellipse(x + 0.62 * w, y - 0.33 * q, 0.1 * q, WHITE);
    c.ellipse(x + 0.65 * w, y - 0.32 * q, 0.062 * q, DARK);
    c.ellipse(x + 0.67 * w, y - 0.345 * q, 0.02 * q, WHITE);
    c.line(x + 0.42 * w, y - 0.52 * q, x + 0.82 * w, y - 0.37 * q, 3.4 * u, DARK);
    c.pop();
    c.pop_alpha();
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
            c.push_rot(sx, sy, 200.0 * sb * ((n % 2) as f32 * 2.0 - 1.0));
            c.push_alpha((3.0 * (1.0 - sb)).clamp(0.0, 1.0));
            spark5(c, k, sx, sy, (0.26 - 0.04 * (n % 3) as f32) * cs * (1.0 - 0.45 * sb), if n % 2 == 0 { k.goldc } else { WHITE });
            c.pop_alpha();
            c.pop();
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
