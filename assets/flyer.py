"""The Bone Dragon on the wing: what Akane fights, up in the air. The same dragon as on the ground (its skull and jaw are dragon_skull.py's,
drawn again smaller, not shrunk), with the rest of it to be seen: a neck, a cage of ribs, claws, two torn wings, a tail. make_sprites.py
packs these with the rest; src/flight.rs puts them together.

It faces left. The skull and its jaw share one space (dragon_skull.py's, SCALE as big). The body's picture has its shoulder at BODY_AT, a
wing's its shoulder at the spot given for each of the eight pictures of its beat (F_WING_AT); the neck and the tail are strings of single
bones the game lays along a curve, so they bend as it flies. python3 flyer.py OUT.png puts it all together to look at."""
import math

import numpy as np
from PIL import Image, ImageDraw

import dragon_skull as ds
import make_dragon as md
from dragon_skull import Art, band, quad, spike, tooth

SCALE = 0.58
M_SKIN = 5
ds.RAMPS[M_SKIN] = ["#120a18", "#201024", "#341a36", "#4c264a", "#66365a", "#844c68", "#a46c78"]

HEAD_W, HEAD_H = round(ds.SKULL_W * SCALE) + 4, round(ds.SKULL_H * SCALE) + 4
JAW_Y = round(ds.JAW_TOP * SCALE) - 2


def head():
    a = Art(HEAD_W, HEAD_H, 11)
    a.place(SCALE, 0, (2, 2))
    ds.build_skull(a)
    j = Art(HEAD_W, HEAD_H, 12)
    j.place(SCALE, 0, (2, 2))
    ds.build_jaw(j)
    return a, a.image(), j.image(crop=(0, JAW_Y, HEAD_W, HEAD_H))


# ── its body ──
BODY_W, BODY_H, BODY_AT = 250, 190, (62, 46)


def claw_foot(a, at, turn, size, base=0.0):
    """Three hooked talons and a thumb, off an ankle or a wrist."""
    x, y = at
    for i, (deg, ln) in enumerate(((-34, 0.85), (-8, 1.0), (18, 0.95), (62, 0.6))):
        t = math.radians(turn + deg)
        k = (x + math.cos(t) * size * ln * 0.55, y + math.sin(t) * size * ln * 0.55)
        u = math.radians(turn + deg + 42)
        tip = (k[0] + math.cos(u) * size * ln * 0.75, k[1] + math.sin(u) * size * ln * 0.75)
        a.plate(a.mask(band([at, k], size * 0.24, size * 0.2)), r=3, base=base)
        a.plate(a.mask(band(quad(k, (k[0] + math.cos(t) * size * 0.3, k[1] + math.sin(t) * size * 0.3), tip, 10), size * 0.24, 1)), r=3, mat=ds.M_TOOTH, seam=0.24, bulge=2.0, base=base)
    a.plate(a.oval(x, y, size * 0.24, size * 0.22), r=4, base=base + 0.05)


def body():
    a = Art(BODY_W, BODY_H, 31)
    sx, sy = BODY_AT
    spine = quad((22, 40), (110, 22), (226, 84), 40)
    at = lambda t: spine[int(t * 40)]
    #  the far side: ribs, a leg and an arm, dark
    for i in range(8):
        x, y = at(0.16 + i * 0.075)
        ln = [70, 82, 88, 86, 78, 66, 52, 38][i]
        a.plate(a.mask(band(quad((x + 8, y + 2), (x + 34, y + ln * 0.55), (x - 2, y + ln * 0.98), 18), 7, 3)), r=3, base=-0.34)
    for pts, w in ((((212, 82), (196, 116)), 10), (((196, 116), (226, 138)), 8)):
        md.long_bone(a, *pts, w, base=-0.3)
    claw_foot(a, (228, 140), 20, 20, -0.28)
    md.long_bone(a, (56, 60), (74, 96), 9, base=-0.32)
    md.long_bone(a, (74, 96), (44, 112), 7, base=-0.3)
    claw_foot(a, (42, 113), 150, 18, -0.28)
    #  the breastbone, a keel under the ribs
    a.plate(a.mask([(36, 100), (52, 112), (92, 124), (130, 120), (122, 130), (84, 138), (48, 126)]), r=7, base=-0.06)
    #  the near ribs, from the spine out and round down to it
    for i in range(8):
        x, y = at(0.12 + i * 0.075)
        ln = [74, 88, 94, 92, 82, 68, 54, 38][i]
        bow = [16, 22, 26, 28, 28, 26, 22, 18][i]
        a.plate(a.mask(band(quad((x + 2, y), (x + bow + 12, y + ln * 0.5), (x - 10 + i * 1.5, y + ln), 20), 10, 4)), r=4, base=0.02 - 0.012 * i)
    #  its spine over them: a knuckle for each bone of it, a spike standing on each
    for i in range(15):
        t = 0.02 + i * 0.068
        x, y = at(min(t, 1))
        h = 13 + 13 * math.sin(math.pi * min(1, 0.25 + i / 16))
        a.plate(a.mask(spike((x, y - 4), (x + 9, y - 6 - h), 10, 2)), r=3, base=-0.02)
        a.plate(a.oval(x, y, 9.5 - i * 0.22, 8.5 - i * 0.2), r=5, base=0.04)
    #  its hips, and the near leg drawn up and trailing
    a.plate(a.mask([(190, 62), (214, 60), (232, 76), (226, 98), (204, 104), (190, 88)]), r=9, base=0.02)
    a.hole(a.mask([(204, 78), (216, 76), (220, 88), (208, 92)]), r=4)
    md.long_bone(a, (208, 90), (176, 124), 13, base=-0.02)
    md.long_bone(a, (176, 126), (212, 154), 10, base=0.0)
    claw_foot(a, (216, 157), 22, 27, 0.0)
    #  its near arm, held in against its chest, claws out
    md.long_bone(a, (58, 58), (78, 104), 12, base=0.0)
    md.long_bone(a, (78, 106), (38, 128), 9, base=0.02)
    claw_foot(a, (34, 130), 150, 25, 0.03)
    #  its shoulder, where the wing hangs
    a.plate(a.mask(band(quad((36, 34), (66, 40), (104, 36), 12), 15, 9)), r=6, base=0.04)
    a.plate(a.oval(sx, sy, 15, 14), r=7, base=0.07)
    for x, y, n, h in ((60, 44, 5, 1.0), (200, 70, 5, 0.6), (92, 128, 6, 0.1), (190, 112, 5, 2.2)):
        a.crack(x, y, n, h, k=0.26)
    return a.image()


# ── its wings ──
WING_W, WING_H, WING_AT = 420, 600, (150, 320)
BIG = 1.22
BEAT = 8


def wing(i):
    """One picture of its beat: the wing as it is spread, seen from the side as it goes up and comes down. A point of it is (how far out
    along the wing, how far back); out along the wing goes up or down in the picture, by how the wing is raised there: the tip a little
    behind the shoulder, so it whips; drawn in a little on its way up."""
    a = Art(WING_W, WING_H, 60)
    t = i / BEAT
    root = 14 + 47 * math.cos(2 * math.pi * t)
    tipa = 12 + 62 * math.cos(2 * math.pi * (t - 0.12))
    up = max(0.0, math.sin(2 * math.pi * (t - 0.06)) * -1)                 # (on its way up)
    fold = 1 - 0.2 * up
    S = 232.0

    def at(s, c):
        #  (its height: added up from the shoulder out, each bit of it at its own slope)
        n = 14
        s, c = s * fold * BIG, c * BIG
        y = sum(math.sin(math.radians(ds_lerp(root, tipa, (s * (k + 0.5) / n) / (S * BIG)))) * s / n for k in range(n))
        mean = math.radians(ds_lerp(root, tipa, s / (S * BIG)))
        return (WING_AT[0] + c * (1 - 0.1 * up) + s * 0.16 + abs(math.cos(mean)) * s * 0.12, WING_AT[1] - y + c * 0.10)
    sh, el, wr = (0, 0), (60, 30), (112, -46)
    tips = [(232, -6), (212, 70), (166, 124), (106, 156)]
    mids = [(184, -56), (174, 2), (144, 42), (106, 62)]
    back = (6, 128)
    lines = []
    for m, tp in zip(mids, tips):
        lines.append(quad(at(*wr), at(*m), at(*tp), 16))
    #  the skin between its fingers, hung from tip to tip in a scallop: each piece a shade off the next, so the folds are seen
    edges = tips + [back]
    for n in range(4):
        p, q = edges[n], edges[n + 1]
        dip = ((p[0] + q[0]) / 2 * 0.86 + wr[0] * 0.14 - 2, (p[1] + q[1]) / 2 * 0.72 + wr[1] * 0.1)
        rim = quad(at(*p), at(*dip), at(*q), 14)
        inner = lines[n]
        other = lines[n + 1][::-1] if n < 3 else [at(*back), at(4, 60), at(*sh), at(*el), at(*wr)]
        m = a.mask(inner + rim[1:] + other)
        a.plate(m, r=9, mat=M_SKIN, base=[-0.02, -0.12, -0.04, -0.16][n], seam=0.1, bulge=1.6, flat=0.1)
        #  (folds: from the wrist out, fanned)
        for f in (0.3, 0.62):
            g = rim[int(f * 14)]
            w = at(*wr)
            ln = [(ds_lerp(w[0], g[0], u), ds_lerp(w[1], g[1], u)) for u in (0.35, 0.65, 0.93)]
            im = Image.new("L", (a.w, a.h), 0)
            ImageDraw.Draw(im).line([(round(x), round(y)) for x, y in ln], fill=255)
            a.lv[(np.array(im) > 0) & m] -= 0.13
    #  torn: bites out of its edge, and holes right through (nothing there: the sky)
    cuts = [[(206, 36), (228, 28), (216, 54), (190, 44)], [(160, 92), (194, 94), (176, 112), (150, 104)], [(60, 128), (84, 136), (66, 172), (44, 158)], [(170, 20), (180, 12), (184, 28), (174, 34)],
            [(126, 66), (140, 62), (138, 84), (124, 82)], [(70, 76), (84, 66), (92, 84), (78, 98)], [(132, 8), (138, 2), (142, 16), (134, 18)], [(30, 92), (40, 84), (42, 104), (32, 110)], [(108, 140), (120, 142), (116, 164), (104, 160)]]
    for cut in cuts:
        m = a.mask([at(*p) for p in cut]) & (a.mat == M_SKIN)
        a.mat[m] = 0
        a.lv[m] = 0
    #  its fingers, over the skin, and a talon where each runs out
    for n, ln in list(enumerate(lines))[::-1]:
        a.plate(a.mask(band(ln, 8.5 - n * 0.6, 2.4)), r=3, base=0.03)
        for u in (5, 10):
            a.plate(a.oval(*ln[u], 4.4 - n * 0.3, 4.0 - n * 0.3), r=3, base=0.07)
    #  the arm: shoulder to elbow, elbow to wrist, and the great hook at the wrist
    s_, e_, w_ = at(*sh), at(*el), at(*wr)
    hook = at(140, -84)
    a.plate(a.mask(band(quad(w_, ((w_[0] + hook[0]) / 2 - 10, (w_[1] + hook[1]) / 2 - 4), hook, 10), 12, 1)), r=4, mat=ds.M_TOOTH, seam=0.24, bulge=2.0)
    md.long_bone(a, e_, w_, 11, base=0.03)
    md.long_bone(a, s_, e_, 14, base=0.05)
    a.plate(a.oval(*w_, 9, 8.5), r=5, base=0.1)
    a.plate(a.oval(*s_, 12, 11), r=6, base=0.08)
    im = a.image()
    x0, y0, x1, y1 = im.getbbox()
    return im.crop((x0, y0, x1, y1)), (WING_AT[0] - x0, WING_AT[1] - y0)


def ds_lerp(a, b, t):
    return a + (b - a) * min(max(t, 0.0), 1.0)


# ── the bones of its neck and its tail ──
def vertebra(size, seed=80):
    """One bone of its neck or tail, its middle in the middle of the picture, lying along the way it goes (to the right), a spike up off it."""
    w = round(size * 2.6) // 2 * 2
    a = Art(w, w, seed)
    c = w / 2
    a.plate(a.mask(spike((c + size * 0.05, c - size * 0.3), (c + size * 0.42, c - size * 1.2), size * 0.52, 2)), r=3, base=-0.04)
    a.plate(a.mask(spike((c, c + size * 0.3), (c + size * 0.3, c + size * 0.86), size * 0.4, -1)), r=3, base=-0.16)
    a.plate(a.mask([(c - size * 0.62, c - size * 0.34), (c + size * 0.5, c - size * 0.42), (c + size * 0.62, c), (c + size * 0.5, c + size * 0.42), (c - size * 0.62, c + size * 0.36), (c - size * 0.5, c)]), r=max(3, round(size * 0.35)), base=0.02)
    a.plate(a.oval(c - size * 0.34, c, size * 0.36, size * 0.44), r=max(3, round(size * 0.3)), base=0.06)
    return a.image()


def sting():
    """The end of its tail: a blade of bone, barbed, its root at the left."""
    a = Art(66, 48, 90)
    a.plate(a.mask(spike((16, 24), (34, 4), 12, 2)), r=3, base=-0.05)
    a.plate(a.mask(spike((18, 26), (38, 45), 11, -2)), r=3, base=-0.12)
    a.plate(a.mask([(4, 19), (22, 16), (38, 14), (63, 23), (40, 31), (22, 32), (4, 29)]), r=7, base=0.04)
    a.darken([(10, 24), (54, 23)], 0.2)
    return a.image()


# ── what it shoots ──
def shot(size, i, n=4):
    """A ball of its fire as it comes at her: a dark rim, so it is seen against anything, red, orange, and a white-hot middle that beats."""
    im = Image.new("RGBA", (size + 4, size + 4), (0, 0, 0, 0))
    px = im.load()
    c = (size + 3) / 2
    r = size / 2
    for y in range(size + 4):
        for x in range(size + 4):
            dx, dy = x - c, y - c
            d = math.hypot(dx, dy) / r
            an = math.atan2(dy, dx)
            wob = 0.025 * math.sin(an * 3 + i * 2 * math.pi / n)
            k = d + wob
            beat = 0.05 * math.sin(i * 2 * math.pi / n)
            col = None
            if k < 0.30 + beat:
                col = "#fffbe6"
            elif k < 0.50 + beat:
                col = "#ffe27a"
            elif k < 0.68:
                col = "#ff9a26"
            elif k < 0.86:
                col = "#ee3c12"
            elif k < 1.06:
                col = "#4a0a10"
            if col:
                px[x, y] = tuple(int(col[j:j + 2], 16) for j in (1, 3, 5)) + (255,)
    return im


CONSTS = {}


def everything():
    art, sk, jw = head()
    hots = [md.hot(art, level) for level in (0, 1)]
    wings = [wing(i) for i in range(BEAT)]
    bd = body()
    s = lambda p: (round(p[0] * SCALE + 2), round(p[1] * SCALE + 2))
    sh1, at1 = md.shards(sk, 0, [s(p) for p in md.SKULL_BREAKS], 5)
    sh2, at2 = md.shards(jw, JAW_Y, [s(p) for p in md.JAW_BREAKS], 6)
    CONSTS.update({
        #  (in the space the skull and jaw share: the hinge, the jaw's top, its eye, the middle of its mouth, its nostril)
        "F_AT": [s(ds.HINGE), (0, JAW_Y), s(ds.EYE), s(ds.MOUTH), s((46, 196))],
        "F_HOT_AT": [at for _, at in hots],
        "F_WING_AT": [at for _, at in wings],
        "F_BODY_AT": [BODY_AT],
        "F_SHARD_AT": at1 + at2,
    })
    return {
        "F_SKULL": [sk, md.white(sk)],
        "F_JAW": [jw, md.white(jw)],
        "F_HOT": [im for im, _ in hots],
        "F_BODY": [bd, md.white(bd)],
        "F_WING": [im for im, _ in wings],
        "F_NECK": [vertebra(n) for n in (26, 22, 18, 14, 11, 9)],
        "F_STING": [sting()],
        "F_SHARD": sh1 + sh2,
        "F_SHOT": [shot(n, i) for n in (14, 24) for i in range(4)],
    }


if __name__ == "__main__":
    import sys
    P = everything()
    C = CONSTS
    out = Image.new("RGBA", (672 * 2, 374 * 2), (58, 18, 22, 255))
    for n, (f, jawd) in enumerate(((0, 0), (2, 1), (4, 0), (6, 1))):
        v = Image.new("RGBA", (672, 374), (72 - 8 * (n % 3), 22, 28, 255))
        hx, hy = 250, 110
        bx, by = hx + 262, hy + 34
        wg, wa = P["F_WING"][f], C["F_WING_AT"][f]
        far = Image.fromarray((np.array(wg) * np.array([0.5, 0.45, 0.5, 1])).astype(np.uint8), "RGBA")
        paste = lambda im, x, y: v.alpha_composite(im.crop((max(0, -x), max(0, -y), im.width, im.height)), (max(0, x), max(0, y))) if x < 672 and y < 374 else None
        paste(far, bx + 16 - wa[0], by - 10 - wa[1])
        paste(P["F_BODY"][0], bx - BODY_AT[0], by - BODY_AT[1])
        hinge = C["F_AT"][0]
        a0, a1 = (hx + hinge[0] - 30, hy + hinge[1] - 50), (bx - 36, by - 4)
        for i in range(6, -1, -1):
            t = i / 6
            m = quad(a0, (a0[0] + 40, a0[1] - 34), a1, 60)[int(t * 60)]
            im = P["F_NECK"][0 if i > 1 else 1]
            paste(im, round(m[0] - im.width / 2), round(m[1] - im.height / 2))
        paste(wg, bx - wa[0], by - wa[1])
        paste(P["F_JAW"][0], hx, hy + JAW_Y + (0 if not jawd else 0))
        sk = P["F_SKULL"][0]
        paste(sk, hx, hy)
        out.paste(v, ((n % 2) * 672, (n // 2) * 374))
    x = 4
    for im in P["F_NECK"] + P["F_STING"] + P["F_SHOT"]:
        out.alpha_composite(im, (x, 4))
        x += im.width + 4
    out.save(sys.argv[1])
    print({k: (len(v), v[0].size) for k, v in P.items()}, C["F_AT"])
