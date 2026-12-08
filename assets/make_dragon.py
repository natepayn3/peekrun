"""The Bone Dragon, at the end of the Barrens, as pixel art: the bones of one of the wasteland's giants, got up again. make_world.py hands
these to make_sprites.py with the rest of the world, and src/atlas.rs says where each is.

It faces left, towards Peek, and is its head: a great skull that fills most of the view, resting on the ground, and its lower jaw (both
drawn, plate by plate, in dragon_skull.py; the game turns the skull up and the jaw down about the hinge to open its mouth, and rears the
whole head to slam). Both also come white, for the moment it is hit. Then what it spits (a bone, turning: sixteen
pictures, all the way round), the war club Peek swings (the same), the great spikes its slam sends along the ground, the earth they throw
up, bits knocked off it, the pieces its head breaks into at the end and the heap it falls into; the dark of its throat and the fire
that shows in its skull as it gets angrier; and its fire itself (dragon_fx.py).

Every part is laid out in the same space, the dragon's own: x to the right and y down from where it stands (on the ground), in the view's
pixels. OFFSET says where the corner of each part's picture is in that space; the game (world.rs, `dragon`) keeps the same numbers.
"""
import math

from PIL import Image, ImageDraw

from make_world import C, lit, mixc, new, quad, rim, solid, thick

BONE, BONE_D, BONE_DD, SOCKET = "#e2d4b6", "#a8987e", "#76684f", "#2a1e18"
LINE = "#3a2a22"          # the dark line round each part
HOT = "#ff6a2a"           # the fire in it

#  where the corner of each part's picture is, in the dragon's own space (see world.rs)
OFFSET = {
    "SKULL": (-255, -308),
    "JAW": (-255, -112),
    "PILE": (-150, -96),
}


def outlined(im, line=LINE):
    """The picture with a dark line round what was drawn (only where it meets nothing)."""
    out = im.copy()
    w, h = im.size
    px = im.load()
    o = out.load()
    for y in range(h):
        for x in range(w):
            if px[x, y][3] == 0 and any(0 <= x + dx < w and 0 <= y + dy < h and px[x + dx, y + dy][3] > 40 for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                o[x, y] = C(line)
    return out


def white(im):
    """The same picture, blazing white where it is drawn (hit)."""
    out = im.copy()
    px = out.load()
    for y in range(out.height):
        for x in range(out.width):
            r, g, b, a = px[x, y]
            if a:
                px[x, y] = (255, 246, 232, a)
    return out


def taper(d, pts, col, w0, w1):
    """A thick line that thins from w0 to w1 along it."""
    n = len(pts) - 1
    for i in range(n):
        w = w0 + (w1 - w0) * i / max(n, 1)
        thick(d, [pts[i], pts[i + 1]], col, max(1, round(w)))


def bone_shape(d, a, b, wide, col, knob=None):
    """A long bone from a to b: its shaft, and at each end two knuckles."""
    thick(d, [a, b], col, wide)
    r = knob or wide * 0.75
    ux, uy = b[0] - a[0], b[1] - a[1]
    n = math.hypot(ux, uy) or 1
    nx, ny = -uy / n, ux / n
    for (x, y) in (a, b):
        for s in (-1, 1):
            cx, cy = x + nx * s * r * 0.8, y + ny * s * r * 0.8
            d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=C(col))


# ── the parts ──

def thrown(turn, frame=48, k=0.74):
    """A bone it spits, `turn` degrees round (its middle in the middle of the picture): the same great thigh bone as the club Peek swings,
    smaller. Two knuckles at one end, a shaft bowed a little, a ball of a head on a short neck at the other with a knob beside it; lit
    from one side, dark on the other, nicked and cracked."""
    im = new(frame, frame)
    d = ImageDraw.Draw(im)
    a = math.radians(turn)
    ux, uy = math.sin(a), -math.cos(a)
    nx, ny = -uy, ux
    c = frame / 2 - 0.5
    at = lambda s, t: (c + ux * (s - 15) * k + nx * t * k, c + uy * (s - 15) * k + ny * t * k)
    dot = lambda s, t, r, col: d.ellipse([at(s, t)[0] - r * k, at(s, t)[1] - r * k, at(s, t)[0] + r * k, at(s, t)[1] + r * k], fill=C(col))
    wide = lambda w: max(1, round(w * k))
    bow = lambda s: 1.2 * math.sin(math.pi * (s + 6) / 34)
    shaft = [(s, bow(s)) for s in range(-6, 29, 2)]
    hi, mid = lit(BONE, 0.35), BONE
    thick(d, [at(s, t) for s, t in shaft], BONE_DD, wide(8.6))
    thick(d, [at(28, 0.8), at(33, -2.5), at(36, -4.5)], BONE_DD, wide(8.6))
    for s, t, r in ((-8, -3.2, 4.8), (-8, 3.2, 4.8), (38, -5.5, 7.6), (31, 4.6, 5.0)):
        dot(s, t, r, BONE_DD)
    thick(d, [at(s, t - 0.8) for s, t in shaft], BONE_D, wide(6))
    thick(d, [at(28, 0), at(33, -3.1), at(36, -5)], BONE_D, wide(6))
    for s, t, r in ((-8, -3.6, 3.7), (-8, 2.6, 3.7), (38, -6.1, 6.3), (31, 3.9, 3.9)):
        dot(s, t, r, BONE_D)
    thick(d, [at(s, t - 1.5) for s, t in shaft[1:-1]], mid, wide(3))
    for s, t, r in ((-8.5, -4.2, 2.6), (-8.5, 2.0, 2.4), (37.4, -6.8, 4.8), (30.6, 3.2, 2.6)):
        dot(s, t, r, mid)
    d.line([at(s, t - 2.4) for s, t in shaft[2:-2]], fill=C(hi), width=1)
    for s, t, r in ((36.4, -8.2, 2.0), (-9.4, -5.0, 1.3), (30.0, 2.4, 1.1)):
        dot(s, t, r, hi)
    d.line([at(-12.5, -0.2), at(-7, -0.4)], fill=C(BONE_DD), width=1)
    for s0, t0, s1, t1 in ((6, -2.5, 8, -1.0), (17, -2.9, 18.5, -1.6), (12, 1.6, 15, 0.4), (21, -0.3, 25, 0.6)):
        d.line([at(s0, t0), at(s1, t1)], fill=C(BONE_DD), width=1)
    d.point([at(24, 1.4), at(26, 0.6)], fill=C("#6a4a3a"))
    return outlined(im)


def club(turn, frame=112):
    """The bone Peek swings, `turn` degrees round (0 is straight up), its grip in the middle of the picture: just a great bone she found
    lying about, a thigh bone as long as she is tall. Two knuckles at the end she holds, a long shaft bowed a little, and at the far end
    its ball of a head on a short neck, with a knob beside it. Old and worn: nicks, cracks and a stain or two."""
    im = new(frame, frame)
    d = ImageDraw.Draw(im)
    a = math.radians(turn)
    ux, uy = math.sin(a), -math.cos(a)     # along it, from the grip out
    nx, ny = -uy, ux                         # across it
    c = frame / 2 - 0.5
    at = lambda s, t: (c + ux * s + nx * t, c + uy * s + ny * t)
    dot = lambda s, t, r, col: d.ellipse([at(s, t)[0] - r, at(s, t)[1] - r, at(s, t)[0] + r, at(s, t)[1] + r], fill=C(col))
    bow = lambda s: 1.2 * math.sin(math.pi * (s + 6) / 34)          # the shaft's bow, across it
    shaft = [(s, bow(s)) for s in range(-6, 29, 2)]
    hi, mid = lit(BONE, 0.35), BONE
    #  the dark of it first: every part, a little fatter (it becomes the shading on the far side)
    thick(d, [at(s, t) for s, t in shaft], BONE_DD, 8)
    thick(d, [at(28, 0.8), at(33, -2.5), at(36, -4.5)], BONE_DD, 8)
    for s, t, r in ((-8, -3.2, 4.6), (-8, 3.2, 4.6), (38, -5.5, 7.4), (31, 4.6, 4.8)):
        dot(s, t, r, BONE_DD)
    #  then its body, a little to the lit side
    thick(d, [at(s, t - 0.8) for s, t in shaft], BONE_D, 6)
    thick(d, [at(28, 0), at(33, -3.1), at(36, -5)], BONE_D, 6)
    for s, t, r in ((-8, -3.6, 3.7), (-8, 2.6, 3.7), (38, -6.1, 6.3), (31, 3.9, 3.9)):
        dot(s, t, r, BONE_D)
    thick(d, [at(s, t - 1.5) for s, t in shaft[1:-1]], mid, 3)
    for s, t, r in ((-8.5, -4.2, 2.6), (-8.5, 2.0, 2.4), (37.4, -6.8, 4.8), (30.6, 3.2, 2.6)):
        dot(s, t, r, mid)
    #  where the light catches it: a line down the shaft, and a gleam on the head and the knuckles
    d.line([at(s, t - 2.4) for s, t in shaft[2:-2]], fill=C(hi), width=1)
    for s, t, r in ((36.4, -8.2, 2.0), (-9.4, -5.0, 1.2), (30.0, 2.4, 1.0)):
        dot(s, t, r, hi)
    #  the groove between the knuckles, and the pit in the ball
    d.line([at(-12, -0.2), at(-6, -0.4)], fill=C(BONE_DD), width=1)
    dot(39.5, -4.4, 0.9, BONE_DD)
    #  wear: nicks and a crack along the shaft, a dark stain near the head
    for s0, t0, s1, t1 in ((6, -2.5, 8, -1.0), (17, -2.9, 18.5, -1.6), (12, 1.6, 15, 0.4), (21, -0.3, 25, 0.6)):
        d.line([at(s0, t0), at(s1, t1)], fill=C(BONE_DD), width=1)
    for s, t in ((24, 1.4), (26, 0.4), (25, 2.2), (34, -1.2)):
        dot(s, t, 0.8, "#6a4a3a")
    return outlined(im)


def long_bone(a, p0, p1, w, base=0.0):
    """A long bone on a picture being built (see dragon_skull.Art): its shaft, and two knuckles at each end."""
    import dragon_skull as ds
    ux, uy = p1[0] - p0[0], p1[1] - p0[1]
    n = math.hypot(ux, uy) or 1
    nx, ny = -uy / n, ux / n
    mid = ((p0[0] + p1[0]) / 2 + nx * w * 0.15, (p0[1] + p1[1]) / 2 + ny * w * 0.15)
    a.plate(a.mask(ds.band([p0, mid, p1], w, w)), r=max(2, round(w / 2)), base=base)
    for (x, y) in (p0, p1):
        for s in (-1, 1):
            r = w * 0.62
            a.plate(a.oval(x + nx * s * r * 0.75, y + ny * s * r * 0.75, r, r), r=max(2, round(r * 0.8)), base=base + 0.04)


def chunk(kind, seed=40):
    """A bit of it, knocked off: 0 a fang, 1 the tip of a horn, 2 a piece of rib, 3 a bone of its neck, 4 a small long bone, 5 and 6 shards
    of its skull, 7 a piece of jaw with two teeth in it. Each in the middle of its picture."""
    import dragon_skull as ds
    a = ds.Art(36, 36, seed + kind)
    if kind == 0:
        m = a.mask(ds.tooth(18, 5, 27, 12, hook=4))
        a.plate(m, r=4, mat=ds.M_TOOTH, seam=0.24, bulge=2.0)
        a.stain(m, 0.6)
    elif kind == 1:
        hm = ds.band(ds.quad((8, 30), (16, 16), (30, 5), 12), 13, 2)
        a.plate(a.mask(hm), r=5)
        for i in range(2, 11, 3):
            a.darken([hm[i], hm[len(hm) - 1 - i]], 0.22)
    elif kind == 2:
        a.plate(a.mask(ds.band(ds.quad((5, 28), (10, 6), (31, 8), 14), 7, 5)), r=3)
    elif kind == 3:
        for b, t in (((18, 14), (18, 3)), ((11, 17), (3, 12)), ((25, 17), (33, 12))):
            a.plate(a.mask(ds.spike(b, t, 8)), r=3, base=-0.05)
        a.plate(a.oval(18, 20, 10, 9), r=6)
        a.hole(a.oval(18, 21, 4, 3.5), r=3)
    elif kind == 4:
        long_bone(a, (9, 26), (27, 10), 6)
    elif kind == 5:
        a.plate(a.mask([(6, 12), (17, 5), (30, 11), (27, 24), (15, 31), (8, 24)]), r=6)
        a.crack(12, 12, 4, 0.6)
    elif kind == 6:
        a.plate(a.mask([(5, 22), (12, 8), (24, 6), (31, 17), (22, 21), (16, 30)]), r=5, base=-0.06)
        a.hole(a.mask([(14, 13), (21, 11), (23, 16), (16, 18)]), r=3)
    else:
        for x, ln in ((12, 12), (22, 9)):
            a.plate(a.mask(ds.tooth(x, 20, ln, 8, down=False)), r=3, mat=ds.M_TOOTH, seam=0.24, bulge=2.0)
        a.plate(a.mask([(4, 19), (30, 18), (33, 25), (20, 30), (6, 27)]), r=5)
    return a.image(rough=0.02)


def spikes(v):
    """What its slam sends along the ground: a cluster of great spikes of bone, as tall as they get (the game pushes them up out of the
    ground and lets them sink back). Two of them, so a row is not the same cluster over and over."""
    import dragon_skull as ds
    w, h = 80, 100
    a = ds.Art(w, h, 14 + v)
    rows = [((12, 52, 16, -6), (64, 60, 16, 7), (24, 76, 20, -3), (54, 70, 20, 5), (39, 96, 26, 1)),
            ((14, 64, 18, -7), (66, 48, 15, 6), (50, 84, 22, 4), (28, 92, 24, -2), (40, 58, 18, 0))][v]
    for x, tall, wide, lean in rows:
        a.plate(a.mask(ds.spike((x, h + 6), (x + lean, h - tall), wide, 2)), r=5)
        for n in range(2):
            y = h - tall * (0.35 + 0.25 * n)
            a.darken([(x - wide * 0.22, y), (x + wide * 0.2, y - 3)], 0.16)
    return a.image(rough=0.02)


def rubble(v):
    """The earth and bits of bone thrown up where something comes out of the ground: a low heap, its bottom row on the ground."""
    import dragon_skull as ds
    w, h = 64, 18
    a = ds.Art(w, h, 18 + v)
    lumps = [((7, 15, 8), (19, 13, 10), (33, 12, 12), (47, 13, 10), (58, 15, 7)), ((9, 14, 9), (23, 12, 11), (38, 14, 9), (50, 12, 10), (59, 15, 6))][v]
    for x, y, r in lumps:
        a.plate(a.oval(x, y + 2, r, r * 0.62), r=4, base=-0.2)
    for x, y in ((14, 8), (41, 6), (53, 9)):
        a.plate(a.mask(ds.spike((x, y + 5), (x + 2, y - 3), 5)), r=2, base=-0.05)
    return a.image(rough=0.025)


def pile():
    """What is left: a heap of its bones. Its skull, fallen on its nose and half sunk in them, its jaw lying beside it, ribs standing up
    out of the heap behind and long bones strewn over the front."""
    import dragon_skull as ds
    w, h = 340, 124
    a = ds.Art(w, h, 21)
    #  the heap itself, dark, and ribs standing up out of it behind
    a.plate(a.mask([(4, h + 4), (30, 98), (90, 84), (170, 80), (250, 86), (310, 100), (336, h + 4)]), r=10, base=-0.3)
    for n, (x, lean, top) in enumerate(((222, -44, 14), (248, -40, 6), (274, -34, 12), (298, -28, 30), (318, -20, 52))):
        a.plate(a.mask(ds.band(ds.quad((x, h), (x + lean * 0.2, top + 10), (x + lean, top), 16), 11, 3)), r=4, base=-0.14 + 0.03 * n)
    for p0, p1, wd in (((60, 96), (22, 108), 7), ((196, 90), (236, 100), 8), ((286, 104), (322, 112), 7)):
        long_bone(a, p0, p1, wd, base=-0.16)
    #  its jaw, thrown down behind the skull; then the skull, nose down
    a.place(0.44, 5, (170, -26))
    ds.build_jaw(a, far=False)
    a.place(0.46, -9, (14, 26))
    ds.build_skull(a, far=False)
    a.place()
    #  what lies over the front of it all
    for p0, p1, wd in (((16, 116), (58, 104), 8), ((70, 118), (118, 112), 9), ((150, 110), (196, 118), 8), ((222, 118), (262, 108), 9),
                       ((276, 119), (312, 116), 7), ((108, 104), (134, 116), 6)):
        long_bone(a, p0, p1, wd)
    for x, y in ((140, 118), (204, 112), (48, 120), (300, 108)):
        a.plate(a.mask(ds.tooth(x, y - 8, 12, 7, hook=3)), r=2, mat=ds.M_TOOTH, seam=0.24, bulge=2.0)
    return a.image(rough=0.02)


#  where the pieces its head breaks into are, about (in the space the skull and jaw share): one piece for each
SKULL_BREAKS = [(62, 200), (150, 172), (236, 150), (318, 158), (408, 168), (404, 52), (318, 62), (330, 228)]
JAW_BREAKS = [(90, 272), (222, 278), (352, 264)]


def shards(im, top, breaks, seed):
    """A picture broken into pieces, one about each of `breaks`: every pixel goes to the nearest of them (roughly: the edges are ragged),
    and each piece gets a dark line along where it broke. `top`: how far down the shared space the picture starts. Gives the pieces, and
    where each one's corner is in that space."""
    import numpy as np

    import dragon_fx as fx
    px = np.array(im)
    h, w = px.shape[:2]
    yy, xx = np.mgrid[0:h, 0:w]
    rough = fx.noise(h, w, seed, cells=(32, 16)) * 9
    near = np.argmin(np.stack([np.hypot(xx - bx, yy + top - by) + rough * (1 if i % 2 else -1) for i, (bx, by) in enumerate(breaks)]), axis=0)
    out, spots = [], []
    for i in range(len(breaks)):
        m = (near == i) & (px[..., 3] > 0)
        if not m.any():
            continue
        part = px.copy()
        part[~m] = 0
        #  the broken edge: where the piece stops but the picture went on
        edge = m & ~ds_erode(m) & ds_erode(px[..., 3] > 0)
        part[edge, :3] = (14, 9, 13)
        ys, xs = np.nonzero(m)
        x0, y0, x1, y1 = xs.min(), ys.min(), xs.max() + 1, ys.max() + 1
        out.append(Image.fromarray(part[y0:y1, x0:x1], "RGBA").copy())
        spots.append((int(x0), int(y0 + top)))
    return out, spots


def ds_erode(m):
    import dragon_skull as ds
    return ds.erode(m)


def gullet(open_, art):
    """The dark of its throat, seen between its jaws when they are `open_` of the way apart: deepest at the hinge, thinning to nothing
    towards its teeth (a mesh of pixels, so what is behind shows through more and more). In the skull's own space."""
    import numpy as np

    import dragon_fx as fx
    import dragon_skull as ds
    w, h = ds.SKULL_W, ds.SKULL_H
    hx, hy = ds.HINGE

    def turned(pts, deg):
        s, c = math.sin(math.radians(deg)), math.cos(math.radians(deg))
        return [(hx + c * (x - hx) - s * (y - hy), hy + s * (x - hx) + c * (y - hy)) for x, y in pts]
    top = turned([(x, 230) for x in range(400, 40, -20)], 20 * open_)
    bot = turned([(x, 250) for x in range(60, 420, 20)], -3 * open_)
    mask = Image.new("L", (w, h), 0)
    ImageDraw.Draw(mask).polygon(top + bot, fill=255)
    m = np.array(mask) > 0
    yy, xx = np.mgrid[0:h, 0:w]
    far = np.hypot(xx - hx, yy - hy)
    bay = np.tile(fx.BAYER, (h // 4 + 1, w // 4 + 1))[:h, :w]
    seen = m & (np.clip((300 - far) / 160, 0, 1) ** 1.4 > bay + 0.04)
    out = np.zeros((h, w, 4), np.uint8)
    out[seen] = C("#1c0e12")
    out[seen & (far < 210)] = C("#12090c")
    out[seen & (far < 120)] = C("#0a0507")
    ys, xs = np.nonzero(seen)
    x0, y0, x1, y1 = xs.min(), ys.min(), xs.max() + 1, ys.max() + 1
    return Image.fromarray(out[y0:y1, x0:x1], "RGBA").copy(), (int(x0), int(y0))


def hot(art, level):
    """The fire in it, showing as it gets angrier: a glow in the holes of its skull, as of a furnace seen through them, and its cracks
    lit from inside (level 0: some of them, dull; level 1: all of them, bright). Laid over the skull, in the skull's own space."""
    import numpy as np

    import dragon_fx as fx
    import dragon_skull as ds
    w, h = art.w, art.h
    heat = np.full((h, w), -9.0)
    nz = fx.noise(h, w, 77, cells=(8, 4))
    yy, xx = np.mgrid[0:h, 0:w]
    for m in art.holes:
        inner = ds.erode(ds.erode(m))
        ys, xs = np.nonzero(inner)
        if len(ys) == 0:
            continue
        cx, by, size = xs.mean(), ys.max(), max(xs.max() - xs.min(), ys.max() - ys.min())
        glow = (0.72 + 0.34 * level) - np.hypot(xx - cx, (yy - by) * 1.25) / size * 1.5 + nz * 0.3
        heat = np.where(inner, np.maximum(heat, glow), heat)
    im = fx.paint(heat, fx.FIRE, (0.1, 0.3, 0.5, 0.7, 0.9, 1.1))
    d = ImageDraw.Draw(im)
    cracks = art.cracks if level else art.cracks[::2]
    for pts in cracks:
        pts = [(round(x), round(y)) for x, y in pts]
        if level:
            d.line([(x, y + 1) for x, y in pts], fill=C(fx.FIRE[1]), width=1)
        d.line(pts, fill=C(fx.FIRE[3] if level else fx.FIRE[1]), width=1)
        if level:
            d.line(pts[:max(2, len(pts) // 2)], fill=C(fx.FIRE[4]), width=1)
    box = im.getbbox()
    return im.crop(box), (box[0], box[1])


#  numbers the game needs beside where each picture is (make_sprites.py writes them into src/atlas.rs): filled in by `everything`
CONSTS = {}


def everything():
    import dragon_fx as fx
    import dragon_skull as ds
    art = ds.Art(ds.SKULL_W, ds.SKULL_H, 11)
    ds.build_skull(art)
    sk, jw, cl = art.image(), ds.jaw(), ds.claw()
    pieces, spots = shards(sk, 0, SKULL_BREAKS, 5)
    more, spots2 = shards(jw, ds.JAW_TOP, JAW_BREAKS, 6)
    throats = [gullet(o, art) for o in (0.25, 0.5, 0.75, 1.0)]
    hots = [hot(art, level) for level in (0, 1)]
    CONSTS.update({
        "D_SHARD_AT": spots + spots2,
        "D_GULLET_AT": [at for _, at in throats],
        "D_HOT_AT": [at for _, at in hots],
        #  (where the coal is in each picture of its eye)
        "D_EYE_AT": [fx.EYE_AT, fx.EYE_BIG_AT],
        #  (and the elbow in the picture of its upper arm)
        "D_ARM_AT": [ds.ARM_ELBOW],
    })
    return {
        "D_SKULL": [sk, white(sk)],
        "D_JAW": [jw, white(jw)],
        "D_CLAW": [cl, white(cl)],
        "D_ARM": [ds.arm()],
        "D_SHARD": pieces + more,
        "D_GULLET": [im for im, _ in throats],
        "D_HOT": [im for im, _ in hots],
        "D_BONE": [thrown(t * 22.5) for t in range(16)],
        "D_CLUB": [club(t * 22.5) for t in range(16)],
        "D_SPIKES": [spikes(0), spikes(1)],
        "D_RUBBLE": [rubble(0), rubble(1)],
        "D_CHUNK": [chunk(k) for k in range(8)],
        "D_PILE": [pile()],
        **fx.everything(),
    }


if __name__ == "__main__":
    #  a look at it, put together as the game puts it, mouth shut, and at its bits: python3 make_dragon.py out.png
    import sys
    parts = everything()
    scene = Image.new("RGBA", (980, 620), C("#cdb083"))
    O = (500, 400)
    put = lambda im, name: scene.alpha_composite(im, (O[0] + OFFSET[name][0], O[1] + OFFSET[name][1]))
    put(parts["D_JAW"][0], "JAW")
    put(parts["D_SKULL"][0], "SKULL")
    scene.alpha_composite(parts["D_HOT"][1], (O[0] + OFFSET["SKULL"][0] + CONSTS["D_HOT_AT"][1][0], O[1] + OFFSET["SKULL"][1] + CONSTS["D_HOT_AT"][1][1]))
    for i, b in enumerate(parts["D_BONE"]):
        scene.alpha_composite(b, (4 + i * 50, 4))
    for i, b in enumerate(parts["D_CHUNK"]):
        scene.alpha_composite(b, (4 + i * 38, 56))
    for i, b in enumerate(parts["D_SPIKES"] + parts["D_RUBBLE"]):
        scene.alpha_composite(b, (4 + i * 84, 100))
    scene.alpha_composite(parts["D_PILE"][0], (4, 420))
    x = 360
    for b in parts["D_SHARD"][:4]:
        scene.alpha_composite(b, (x, 420))
        x += b.width + 6
    scene.alpha_composite(parts["D_GULLET"][3], (720, 60))
    scene = scene.resize((scene.width * 2, scene.height * 2), Image.NEAREST)
    scene.save(sys.argv[1] if len(sys.argv) > 1 else "dragon.png")
