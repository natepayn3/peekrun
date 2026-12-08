"""Peek Run's world, as pixel art: what is far off (sun, moon, mountains, clouds, hills, trees, towers, bones, stones) and what the ground is
built of (a tile of its inside, what lies on it, its sides, a ledge), for each of the six lands. make_sprites.py puts these beside Peek's own
pictures in peek.png and writes where each one is to src/atlas.rs.

The lands: 0 the meadow, 1 the ice, 2 the desert, 3 the lava cave, 4 the neon city, 5 the wasteland."""
import math
import random

from PIL import Image, ImageDraw


def C(h, a=255):
    h = h.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), a)


def mixc(a, b, t):
    a, b = C(a), C(b)
    return "#%02x%02x%02x" % tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


def lit(c, k):
    """A colour towards white (k above 0) or black."""
    return mixc(c, "#ffffff" if k > 0 else "#000000", abs(k))


def new(w, h):
    return Image.new("RGBA", (w, h), (0, 0, 0, 0))


def solid(im, x, y):
    return 0 <= x < im.width and 0 <= y < im.height and im.getpixel((x, y))[3] > 0


def rim(im, col, dx=-1, dy=-1, deep=1):
    """Light along the edges that face (dx, dy)."""
    src = im.copy()
    for y in range(im.height):
        for x in range(im.width):
            if solid(src, x, y) and any(not solid(src, x + dx * n, y + dy * n) for n in range(1, deep + 1)):
                im.putpixel((x, y), C(col))


def checker(im, col, where, odd=0):
    """Every other pixel of what is drawn, where `where(x, y)` says."""
    for y in range(im.height):
        for x in range(im.width):
            if (x + y + odd) % 2 == 0 and solid(im, x, y) and where(x, y):
                im.putpixel((x, y), C(col))


def quad(p0, p1, p2, n=24):
    """A curve from p0 to p2, pulled towards p1."""
    return [((1 - t) ** 2 * p0[0] + 2 * (1 - t) * t * p1[0] + t * t * p2[0], (1 - t) ** 2 * p0[1] + 2 * (1 - t) * t * p1[1] + t * t * p2[1]) for t in [i / n for i in range(n + 1)]]


def thick(d, pts, col, w):
    d.line(pts, fill=C(col), width=w)
    for x, y in pts:
        d.ellipse([x - w / 2, y - w / 2, x + w / 2 - 1, y + w / 2 - 1], fill=C(col))


# ── the sky ──

def sun():
    im = new(72, 72)
    d = ImageDraw.Draw(im)
    d.ellipse([1, 1, 70, 70], fill=C("#ffe08a"))
    checker(im, "#f6c964", lambda x, y: (x - 30) ** 2 + (y - 30) ** 2 > 30 ** 2)
    d.ellipse([10, 9, 44, 43], fill=C("#fff0b8"))
    checker(im, "#ffe08a", lambda x, y: 15 ** 2 < (x - 27) ** 2 + (y - 26) ** 2 <= 18 ** 2)
    return im


def moon():
    im = new(72, 72)
    d = ImageDraw.Draw(im)
    d.ellipse([1, 1, 70, 70], fill=C("#f4f6ff"))
    for cx, cy, r in ((22, 40, 6), (34, 56, 4), (16, 24, 3)):
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=C("#d5dcf0"))
        d.arc([cx - r, cy - r, cx + r, cy + r], 180, 300, fill=C("#b9c3de"))
    #  (a crescent: a bite out of it, up and to the right)
    bite = Image.new("L", (72, 72), 255)
    ImageDraw.Draw(bite).ellipse([49 - 31, 28 - 31, 49 + 31, 28 + 31], fill=0)
    im.putalpha(Image.composite(im.getchannel("A"), Image.new("L", (72, 72), 0), bite))
    return im


def city_sun():
    """The city's low sun: yellow down to pink, in steps, and cut across in bands that widen."""
    n = 150
    im = new(n, n)
    steps = [mixc("#ffe14a", "#ff2bd6", i / 7) for i in range(8)]
    for y in range(n):
        f = y / n * 7.999
        for x in range(n):
            if (x - 74.5) ** 2 + (y - 74.5) ** 2 <= 74 ** 2:
                i = int(f)
                if f - i > 0.7 and (x + y) % 2 == 0 and i < 7:
                    i += 1
                im.putpixel((x, y), C(steps[i]))
    d = ImageDraw.Draw(im)
    for b in range(6):
        y0 = 71 + round(13.4 * b)
        d.rectangle([0, y0, n, y0 + 1 + round(1.3 * b)], fill=(0, 0, 0, 0))
    return im


def sigil():
    im = new(124, 124)
    d = ImageDraw.Draw(im)
    d.ellipse([2, 2, 121, 121], outline=C("#3a1410"), width=3)
    d.line([(12, 33), (112, 33), (62, 120), (12, 33)], fill=C("#3a1410"), width=2)
    return im


def cloud(v):
    im = new(96, 46)
    d = ImageDraw.Draw(im)
    bumps = ((20, 30, 16), (44, 20, 19), (68, 26, 15), (84, 34, 10)) if v == 0 else ((16, 34, 11), (36, 26, 15), (60, 18, 17), (80, 30, 13))
    for cx, cy, r in bumps:
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=C("#ffffff"))
    d.rectangle([8, 30, 88, 41], fill=C("#ffffff"))
    d.rectangle([0, 42, 96, 46], fill=(0, 0, 0, 0))
    src = im.copy()
    for y in range(46):
        for x in range(96):
            if solid(src, x, y) and y >= 34 and (y >= 38 or (x + y) % 2 == 0):
                im.putpixel((x, y), C("#d9e4f4"))
    return im


def far_tower(v, blink):
    """A tower of the city, far off: lit floors, and on some a mast with a light that blinks."""
    w, h = ((44, 110), (60, 170), (76, 225))[v]
    im = new(w, h + 22)
    d = ImageDraw.Draw(im)
    tc = "#331857"
    d.rectangle([0, 22, w - 1, h + 21], fill=C(tc))
    d.rectangle([0, 22, 3, h + 21], fill=C(lit(tc, 0.07)))
    rnd = random.Random(40 + v)
    for r in range(11):
        y = 22 + 11 + r * 19
        if y + 6 < h + 22:
            col = ("#35e8ff", "#ff2bd6", "#ffe14a")[(v + r) % 3]
            d.rectangle([6, y, 6 + round((w - 14) * rnd.uniform(0.45, 1.0)), y + 3], fill=C(mixc(tc, col, rnd.uniform(0.3, 0.55))))
    if v != 1:
        d.line([(w // 2, 22), (w // 2, 4)], fill=C(tc))
        d.rectangle([w // 2 - 1, 2, w // 2 + 1, 4], fill=C("#ff4d5e" if blink else lit(tc, 0.15)))
    return im


MOUNT = ["#6f9acf", "#bcd3ee", "#c39272", "#9d896f"]        # the meadow's, the ice's, the desert's (a mesa), the wasteland's


def mountain(kind):
    w, h = 320, 250
    im = new(w, h)
    d = ImageDraw.Draw(im)
    col = MOUNT[kind]
    dark = lit(col, -0.12)
    if kind == 2:
        #  a mesa: a flat top, a step each side, layers across it
        d.polygon([(0, h), (26, 168), (44, 108), (58, 102), (92, 102), (102, 76), (214, 76), (226, 104), (262, 110), (284, 176), (320, h)], fill=C(col))
        d.polygon([(170, 76), (214, 76), (226, 104), (262, 110), (284, 176), (320, h), (196, h), (184, 150)], fill=C(dark))
        for y in (96, 126, 160, 198, 232):
            for x in range(w):
                yy = y + round(2 * math.sin(x / 23))
                if solid(im, x, yy):
                    im.putpixel((x, yy), C(lit(col, -0.22)))
                    if solid(im, x, yy + 1) and x % 2 == 0:
                        im.putpixel((x, yy + 1), C(lit(col, -0.22)))
        checker(im, lit(col, 0.16), lambda x, y: y < 90 and x < 170)
    else:
        d.polygon([(0, h), (38, 196), (66, 172), (104, 96), (132, 44), (150, 4), (170, 32), (192, 74), (216, 98), (242, 152), (282, 206), (320, h)], fill=C(col))
        ridge = [(150, 4), (160, 58), (150, 112), (172, 172), (166, h)]
        d.polygon(ridge + [(320, h), (282, 206), (242, 152), (216, 98), (192, 74), (170, 32)], fill=C(dark))
        #  a second ridge, lower, on its lit side
        d.line([(104, 96), (116, 150), (104, 200), (112, h)], fill=C(lit(col, -0.07)), width=2)
        if kind != 3:
            line = 76 if kind == 0 else 128
            src = im.copy()
            for y in range(h):
                for x in range(w):
                    if solid(src, x, y):
                        edge = line + 16 * abs(((x + 9) % 36) / 18 - 1) - (10 if 140 < x < 180 else 0)
                        if y < edge - 1 or (y < edge + 1 and (x + y) % 2 == 0):
                            im.putpixel((x, y), C("#ffffff" if src.getpixel((x, y)) == C(col) else "#dbe6f6"))
        else:
            for x0, y0 in ((120, 120), (136, 170), (196, 140), (222, 200), (80, 200)):
                d.line([(x0, y0), (x0 + 5, y0 + 16), (x0 + 2, y0 + 30)], fill=C(lit(col, -0.2)))
    rim(im, lit(col, 0.22), -1, -1)
    return im


HILL = ["#77c3d1", "#def0fa", "#d0bc90", "#2e151a", "#241039", "#967e67"]
BUSH = ["#62a8ba", "#ffffff", "#a8875a", "#1f0d12", "#170a28", "#7a6654"]


def hill(land):
    """A hill: the top of a great round, light on its shoulder, and on it bushes (drifts of snow; scrub; boulders)."""
    w, h = 360, 150
    im = new(w, h)
    d = ImageDraw.Draw(im)
    col = HILL[land]
    d.ellipse([0, 0, w - 1, 2 * h + 20], fill=C(col))
    checker(im, lit(col, 0.14), lambda x, y: ((x - 130) / 100) ** 2 + ((y - 34) / 26) ** 2 < 1)
    hi = Image.new("L", (w, h), 0)
    ImageDraw.Draw(hi).ellipse([60, 14, 180, 44], fill=255)
    im.paste(Image.new("RGBA", (w, h), C(lit(col, 0.14))), (0, 0), Image.composite(hi, Image.new("L", (w, h), 0), im.getchannel("A")))
    checker(im, lit(col, -0.1), lambda x, y: y > 104)
    for row in range(11):
        for n in range(-1, 20):
            x, y = n * 20 + (10 if row % 2 else 0) + (row * 7) % 5, 10 + row * 13
            if solid(im, x, y) and solid(im, x + 11, y) and solid(im, x + 5, y - 5) and (n * 3 + row * 5) % 7 != 0:
                d.arc([x, y - 4, x + 11, y + 5], 180, 360, fill=C(lit(col, 0.11 if row < 5 else -0.09)))
    rnd = random.Random(70 + land)
    for n in range(8):
        a = math.radians(205 + 130 * (n + rnd.random() * 0.6) / 8)
        dist = rnd.uniform(0.66, 0.92)
        bx, by = 180 + 180 * dist * math.cos(a), 170 + 170 * dist * math.sin(a)
        q = rnd.uniform(6, 11)
        d.chord([bx - q * 1.5, by - q, bx + q * 1.5, by + q], 180, 360, fill=C(BUSH[land]))
        d.line([(bx - q, by - q * 0.6), (bx - 1, by - q + 1)], fill=C(lit(BUSH[land], 0.25 if land != 1 else -0.08)))
    rim(im, lit(col, 0.2), 0, -1, 2)
    return im


# ── what stands nearer: a line of trees, or what the land has instead ──

def tree(tall):
    """A round tree, the meadow's."""
    w, h = 120, (236, 184)[tall]
    im = new(w, h)
    d = ImageDraw.Draw(im)
    trunk, leaf, deep = "#636262", "#69dbaf", "#52b08c"
    d.rectangle([55, 70, 64, h], fill=C(trunk))
    d.rectangle([62, 70, 64, h], fill=C(lit(trunk, -0.2)))
    d.line([(60, 128), (80, 108)], fill=C(trunk), width=4)
    crown = new(w, h)
    cd = ImageDraw.Draw(crown)
    cd.ellipse([8, 34, 68, 94], fill=C(deep))
    cd.ellipse([56, 34, 112, 90], fill=C(deep))
    cd.ellipse([20, 2, 100, 82], fill=C(leaf))
    rnd = random.Random(11 + tall)
    for n in range(46):
        x, y = rnd.randint(12, 108), rnd.randint(6, 90)
        if solid(crown, x, y) and solid(crown, x + 5, y + 3):
            up = (x - 50) + (y - 40) < 0
            col = lit(leaf, 0.3) if up else lit(deep, -0.14)
            cd.arc([x, y, x + 7, y + 6], 180, 320, fill=C(col))
    rim(crown, lit(leaf, 0.35), -1, -1)
    rim(crown, lit(deep, -0.25), 1, 1)
    im.alpha_composite(crown)
    return im


def fir(tall):
    """A fir with snow on it, the ice's."""
    w, h = 100, (236, 184)[tall]
    im = new(w, h)
    d = ImageDraw.Draw(im)
    green, trunk = "#497f79", "#6f6a70"
    d.rectangle([46, 120, 54, h], fill=C(trunk))
    d.rectangle([52, 120, 54, h], fill=C(lit(trunk, -0.2)))
    for n, (half, top) in enumerate(((22, 4), (32, 42), (42, 84))):
        foot = top + 58
        pts = [(50, top)]
        teeth = 5 + n
        for i in range(teeth + 1):
            x = 50 + half - 2 * half * i / teeth
            pts += [(x, foot - (0 if i % 1 == 0 else 0))]
            if i < teeth:
                pts += [(x - half / teeth, foot - 9)]
        d.polygon(pts, fill=C(green))
        src = im.copy()
        for y in range(top, foot):
            for x in range(50, w):
                if solid(src, x, y) and src.getpixel((x, y)) == C(green) and (x > 58 or (x + y) % 2 == 0):
                    im.putpixel((x, y), C(lit(green, -0.16)))
        #  snow: down from its point, with a ragged edge
        for y in range(top, top + 30):
            for x in range(w):
                if solid(im, x, y) and im.getpixel((x, y))[:3] in (C(green)[:3], C(lit(green, -0.16))[:3]):
                    edge = top + 14 + 8 * abs(((x + 3) % 14) / 7 - 1) + abs(x - 50) * 0.25
                    if y < edge:
                        im.putpixel((x, y), C("#ffffff" if x < 54 else "#d8e6f4"))
    return im


def saguaro(tall):
    """A tall cactus, the desert's."""
    w, h = 80, (236, 184)[tall]
    im = new(w, h)
    d = ImageDraw.Draw(im)
    col = "#6fb791"
    d.rounded_rectangle([32, 2, 47, h + 8], 8, fill=C(col))
    for pts in ([(40, h * 0.5), (14, h * 0.5), (14, h * 0.5 - 34)], [(40, h * 0.36), (66, h * 0.36), (66, h * 0.36 - 44)]):
        thick(d, pts, col, 11)
    src = im.copy()
    for y in range(h):
        for x in range(w):
            if solid(src, x, y) and not solid(src, x + 3, y):
                im.putpixel((x, y), C(lit(col, -0.2)))
    for x in (36, 41):
        d.line([(x, 8), (x, h)], fill=C(lit(col, 0.22 if x == 36 else -0.1)))
    d.line([(12, h * 0.5 - 30), (12, h * 0.5 - 6)], fill=C(lit(col, 0.22)))
    d.line([(64, h * 0.36 - 40), (64, h * 0.36 - 6)], fill=C(lit(col, 0.22)))
    for n in range(10):
        y = 14 + n * (h - 20) // 10
        d.point([(31 if n % 2 else 48, y), (30 if n % 2 else 49, y - 1)], fill=C("#e8f4e0"))
    return im


ROCK = "#341b22"


def spike(tall, down):
    """A spike of the cave's rock: from the floor, or from the roof."""
    w, h = ((70, 60)[down], ((214, 150), (150, 100))[down][tall])
    im = new(w, h)
    d = ImageDraw.Draw(im)
    m = w // 2
    d.polygon([(2, h), (m - 5, 6), (m - 1, 0), (m + 4, 8), (w - 3, h)], fill=C(ROCK))
    d.polygon([(2, h), (m - 5, 6), (m - 1, 0), (m - 4, h)], fill=C(lit(ROCK, 0.08)))
    for x0, y0 in ((m - 8, h * 0.45), (m + 6, h * 0.62), (m - 2, h * 0.8)):
        d.line([(x0, y0), (x0 + 4, y0 + 12), (x0 + 1, y0 + 24)], fill=C(lit(ROCK, -0.3)))
    rim(im, lit(ROCK, 0.2), -1, 0)
    return im.transpose(Image.FLIP_TOP_BOTTOM) if down else im


def tower(v, dim):
    """A tower of the city, near: a rail of light along its roof, lit windows, and a sign down its side that flickers."""
    w, h = ((66, 250), (86, 190))[v]
    cc = ("#35e8ff", "#ff2bd6")[v]
    im = new(w + 6, h + 4)
    d = ImageDraw.Draw(im)
    d.rectangle([3, 4, w + 2, h + 3], fill=C("#0d0a24"))
    d.rectangle([3, 4, 5, h + 3], fill=C("#171238"))
    d.rectangle([1, 2, w + 4, 5], fill=C(cc)[:3] + (70,))
    d.rectangle([3, 4, w + 2, 5], fill=C(cc))
    rnd = random.Random(90 + v)
    for r in range(9):
        for n in range(3):
            y = 4 + 17 + r * 23
            if y + 10 < h:
                x = 3 + round(0.1 * w) + n * round(0.2 * w)
                d.rectangle([x, y, x + round(0.13 * w), y + 9], fill=C("#ffe9a8" if rnd.random() < 0.55 else "#2a2550"))
    sx = 3 + round(0.78 * w)
    d.rectangle([sx - 3, 4 + 12, sx + round(0.14 * w) + 3, 4 + 12 + 88], fill=C(cc)[:3] + (30 if dim else 60,))
    d.rectangle([sx, 4 + 15, sx + round(0.14 * w), 4 + 15 + 82], fill=C(mixc("#0d0a24", cc, 0.5) if dim else cc))
    if not dim:
        d.line([(sx + 1, 4 + 17), (sx + 1, 4 + 15 + 78)], fill=C(lit(cc, 0.5)))
    return im


BONE, BONE_D, SOCKET = "#d7c8aa", "#a0917a", "#2a1e18"


def skull():
    """The bones of a giant, the wasteland's: a horned skull on its neck, its jaw fallen open."""
    im = new(216, 240)
    d = ImageDraw.Draw(im)
    for v in range(8):
        x, y = 62 - v * 4, 118 + v * 17
        d.ellipse([x - 16, y - 9, x + 16, y + 9], fill=C(BONE_D))
        d.ellipse([x - 12, y - 8, x + 12, y + 4], fill=C(BONE))
    thick(d, quad((52, 70), (4, 62), (16, 6)), BONE_D, 13)
    thick(d, quad((92, 56), (46, 40), (58, 2)), BONE, 13)
    head = [(38, 100), (48, 70), (86, 52), (128, 54), (166, 72), (198, 90), (204, 104), (196, 112), (112, 120), (62, 118)]
    d.polygon(head, fill=C(BONE))
    d.polygon([(38, 100), (62, 118), (112, 120), (196, 112), (204, 104), (150, 104), (90, 108)], fill=C(BONE_D))
    d.ellipse([84, 68, 116, 92], fill=C(SOCKET))
    d.rectangle([101, 79, 103, 81], fill=C("#ff8a3a"))
    d.line([(74, 66), (96, 60), (122, 66)], fill=C(BONE_D), width=3)
    d.ellipse([180, 92, 190, 98], fill=C(SOCKET))
    d.line([(132, 62), (140, 76), (136, 86), (146, 96)], fill=C(BONE_D))
    for n in range(8):
        x = 112 + n * 11
        d.polygon([(x - 4, 116), (x + 4, 115), (x, 116 + 20 - 2 * abs(n - 5) - 6 * (n % 2))], fill=C(BONE))
    d.polygon([(58, 134), (84, 150), (150, 162), (182, 156), (176, 150), (150, 152), (96, 138), (66, 126)], fill=C(BONE_D))
    for n in range(6):
        x = 100 + n * 13
        d.polygon([(x - 3, 146 + n), (x + 3, 147 + n), (x + 1, 134 + n)], fill=C(BONE))
    rim(im, lit(BONE, 0.3), -1, -1)
    return im


def ribs():
    im = new(176, 244)
    d = ImageDraw.Draw(im)
    for r in range(4):
        rx = 66 + r * 23
        rh = 236 * (0.95 - 0.12 * abs(r - 1.5))
        pts = quad((rx, 244), (rx - 60, 244 - 0.95 * rh), (rx + 38, 244 - rh))
        thick(d, pts, BONE_D, 11 - r)
        thick(d, [(x - 2, y) for x, y in pts], BONE, 6 - r // 2)
        d.ellipse([rx + 33, 244 - rh - 4, rx + 42, 244 - rh + 4], fill=C(BONE))
    return im


STONE, WOOD = "#5c5144", "#322820"


def stone(sign, dim):
    """A standing stone of the wasteland: a sign cut in it that still glows (a cross upside down; an eye in a triangle) over lines of writing."""
    im = new(62, 310)
    d = ImageDraw.Draw(im)
    d.polygon([(4, 310), (9, 24), (33, 0), (54, 16), (58, 310)], fill=C(STONE))
    d.polygon([(4, 310), (9, 24), (33, 0), (24, 310)], fill=C(lit(STONE, 0.08)))
    red = mixc(STONE, "#ff4a2a", 0.45 if dim else 1.0)
    if sign == 0:
        d.rectangle([29, 30, 32, 86], fill=C(red))
        d.rectangle([18, 66, 44, 69], fill=C(red))
    else:
        d.line([(16, 40), (46, 40), (31, 80), (16, 40)], fill=C(red), width=3)
        d.ellipse([23, 46, 39, 56], outline=C(red), width=2)
        d.rectangle([30, 50, 32, 52], fill=C(red))
    rnd = random.Random(300 + sign)
    faint = mixc(STONE, "#ff4a2a", 0.2 if dim else 0.4)
    for n in range(4):
        y = 106 + n * 12
        gap = 19 + round(11 * rnd.random())
        d.line([(19, y), (gap - 1, y)], fill=C(faint), width=2)
        d.line([(gap + 3, y), (43, y)], fill=C(faint), width=2)
    for x0, y0 in ((40, 150), (14, 210), (44, 250)):
        d.line([(x0, y0), (x0 + 3, y0 + 10), (x0, y0 + 20)], fill=C(lit(STONE, -0.25)))
    return im


def cross(ring):
    """A cross of black wood set upside down in the wasteland, leaning."""
    im = new(110, 316)
    d = ImageDraw.Draw(im)
    d.rectangle([49, 8, 61, 316], fill=C(WOOD))
    d.rectangle([49, 8, 52, 316], fill=C(lit(WOOD, 0.08)))
    d.rectangle([20, 186, 90, 197], fill=C(WOOD))
    d.line([(20, 186), (90, 186)], fill=C(lit(WOOD, 0.08)))
    if ring:
        d.ellipse([34, 171, 76, 213], outline=C(WOOD), width=3)
    return im.rotate(5, resample=Image.NEAREST, center=(55, 316))


def tooth(v):
    """A tooth of the cave's roof."""
    w, h = ((36, 64), (28, 40), (22, 22))[v]
    im = new(w, h)
    d = ImageDraw.Draw(im)
    col = "#2e222c"
    d.polygon([(0, 0), (w - 1, 0), (w // 2 + 1, h - 1), (w // 2 - 1, h - 1)], fill=C(col))
    d.polygon([(0, 0), (w // 3, 0), (w // 2 - 1, h - 1)], fill=C(lit(col, 0.09)))
    return im


# ── the ground: a tile of its inside (112 square: three tiles each way, and it meets itself), what lies on it (112 across, the ground's top
#    at its row 8), its side (12 across, 112 down), and a ledge (12, 112, 12 across) ──

T = 112
SOIL = ["#22384a", "#9cc6e8", "#c88e55", "#2a1c25", "#151b2b", "#5e4f43"]
EDGE = ["#3a6076", "#d2eafc", "#e3b06c", "#55404a", "#2c3654", "#8a7563"]


def wrap_px(im, x, y, col):
    im.putpixel((round(x) % T, round(y) % T), C(col))


def walk(im, rnd, col, steps, straight=0.7, start=None, heading=None):
    """A line that wanders (a crack, a vein), meeting itself round the tile's edges."""
    x, y = start or (rnd.randrange(T), rnd.randrange(T))
    a = heading if heading is not None else rnd.uniform(0, 6.28)
    pts = []
    for _ in range(steps):
        wrap_px(im, x, y, col)
        pts.append((round(x) % T, round(y) % T))
        if rnd.random() > straight:
            a += rnd.choice((-0.8, 0.8))
        x, y = x + math.cos(a), y + math.sin(a)
    return pts


def fill(land, frame):
    im = Image.new("RGBA", (T, T), C(SOIL[land]))
    d = ImageDraw.Draw(im)
    rnd = random.Random(500 + land)
    base = SOIL[land]

    def blob(cx, cy, rx, ry, col):
        for ox in (-T, 0, T):
            for oy in (-T, 0, T):
                d.ellipse([cx + ox - rx, cy + oy - ry, cx + ox + rx, cy + oy + ry], fill=C(col))

    if land == 0:
        #  earth: clods a little lighter, seams a little darker, and stones in it
        for _ in range(16):
            blob(rnd.randrange(T), rnd.randrange(T), rnd.randint(6, 13), rnd.randint(4, 8), lit(base, 0.045))
        for y0 in (20, 58, 94):
            for x in range(T):
                if (x // 9 + y0) % 4:
                    wrap_px(im, x, y0 + 3 * math.sin(x * 2 * math.pi / T * 2 + y0), lit(base, -0.22))
        for _ in range(150):
            x, y, n = rnd.randrange(T), rnd.randrange(T), rnd.randint(2, 5)
            for i in range(n):
                wrap_px(im, x + i, y - i, lit(base, -0.2 if (x + y) % 3 else 0.09))
        for _ in range(9):
            cx, cy, r = rnd.randrange(T), rnd.randrange(T), rnd.randint(2, 4)
            blob(cx, cy, r + 1, r, "#5b7a8c")
            blob(cx + 1, cy + 1, r, r - 1, "#48667a")
            wrap_px(im, cx - 1, cy - 1, "#86a3b3")
    elif land == 1:
        #  ice: a sheen across it in slanted bands, cracks, and bubbles frozen in
        for y in range(T):
            for x in range(T):
                s = (x + y) % 56
                if s < 9 or (s < 12 and (x + y // 2) % 2 == 0):
                    im.putpixel((x, y), C(lit(base, 0.16)))
                elif 30 < s < 34:
                    im.putpixel((x, y), C(lit(base, -0.06)))
        for _ in range(5):
            walk(im, rnd, "#f2fbff", rnd.randint(24, 46), 0.62)
        for _ in range(8):
            cx, cy = rnd.randrange(4, T - 4), rnd.randrange(4, T - 4)
            d.ellipse([cx - 2, cy - 2, cx + 1, cy + 1], outline=C("#e4f4ff"))
    elif land == 2:
        #  sandstone, in bands
        bands = ["#c88e55", "#b97c48", "#d59b60", "#c08450", "#cf9458", "#b4763f", "#d8a468", "#bd8049"]
        for y in range(T):
            for x in range(T):
                yy = (y + round(2 * math.sin(x * 2 * math.pi / T * 2))) % T
                b = yy // 14
                col = bands[b]
                if yy % 14 == 0:
                    col = lit(col, -0.2)
                elif yy % 14 == 13 and x % 2 == 0:
                    col = bands[(b + 1) % 8]
                im.putpixel((x, y), C(col))
        for _ in range(40):
            wrap_px(im, rnd.randrange(T), rnd.randrange(T), lit(base, -0.25))
    elif land == 3:
        #  dark rock, veins of lava in it that glow and dim
        for _ in range(14):
            blob(rnd.randrange(T), rnd.randrange(T), rnd.randint(7, 14), rnd.randint(5, 9), lit(base, -0.22))
        veins = []
        for n in range(4):
            veins += walk(im, rnd, base, 80, 0.6, (n * 28 + 6, rnd.randrange(T)), 1.57 + rnd.uniform(-0.5, 0.5))
            veins += walk(im, rnd, base, 40, 0.6)
        for x, y in veins:
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1), (2, 0), (-2, 0)):
                im.putpixel(((x + dx) % T, (y + dy) % T), C("#6a2418" if frame == 0 else "#521c18"))
        for i, (x, y) in enumerate(veins):
            hot = (i // 7 + frame) % 3 == 0
            im.putpixel((x, y), C("#ffc070" if hot else "#ff6a2a" if frame == 0 else "#e0561e"))
    elif land == 4:
        #  plating bolted in courses, a rivet in each corner, and lit traces along some courses, a pulse running down them
        for row in range(4):
            y0 = row * 28
            off = 28 if row % 2 else 0
            d.line([(0, y0), (T, y0)], fill=C("#0b0f1a"))
            d.line([(0, y0 + 1), (T, y0 + 1)], fill=C("#232c46"))
            for px in (off, off + 56):
                x = px % T
                d.line([(x, y0), (x, y0 + 27)], fill=C("#0b0f1a"))
                for rx, ry in ((3, 4), (-4, 4), (3, 24), (-4, 24)):
                    wrap_px(im, x + rx, y0 + ry, "#46547a")
            shade = lit(base, (0.05, -0.08, 0.0, 0.03)[row])
            for y in range(y0 + 2, y0 + 28):
                for x in range(T):
                    if im.getpixel((x, y)) == C(base):
                        im.putpixel((x, y), C(shade))
        for row, neon in ((1, "#35e8ff"), (3, "#ff2bd6")):
            y = row * 28 + 14
            d.line([(0, y), (T, y)], fill=C(mixc(base, neon, 0.42)))
            px = (18 + row * 20 + frame * 56) % T
            for i in range(12):
                wrap_px(im, px + i, y, neon if i < 9 else "#ffffff")
            nx = 40 + row * 17
            d.line([(nx, y), (nx, y + 8)], fill=C(mixc(base, neon, 0.42)))
            d.rectangle([nx - 1, y + 8, nx + 1, y + 10], fill=C(neon))
    else:
        #  dead earth, cracked, with bones in it
        for _ in range(12):
            blob(rnd.randrange(T), rnd.randrange(T), rnd.randint(7, 14), rnd.randint(4, 8), lit(base, 0.05))
        for _ in range(170):
            x, y, n = rnd.randrange(T), rnd.randrange(T), rnd.randint(2, 5)
            for i in range(n):
                wrap_px(im, x + i, y - i, lit(base, -0.16 if (x + y) % 3 else 0.1))
        for _ in range(7):
            walk(im, rnd, lit(base, -0.3), rnd.randint(30, 60), 0.66)
        for _ in range(6):
            cx, cy, a = rnd.randrange(8, T - 8), rnd.randrange(8, T - 8), rnd.uniform(0, 3.14)
            ex, ey = cx + 7 * math.cos(a), cy + 7 * math.sin(a)
            d.line([(cx, cy), (ex, ey)], fill=C("#e9dfc6"))
            for bx, by in ((cx, cy), (ex, ey)):
                d.rectangle([bx - 1, by - 1, bx, by], fill=C("#e9dfc6"))
        d.rectangle([70, 40, 75, 44], fill=C("#e9dfc6"))
        d.rectangle([71, 45, 74, 46], fill=C("#e9dfc6"))
        d.point([(71, 42), (74, 42)], fill=C(SOCKET))
    return im


def cap(land):
    """What lies on the ground: turf in tufts with blades standing up, snow in drifts, rippled sand, a scorched crust, a steel deck, dust."""
    im = new(T, 28)
    rnd = random.Random(600 + land)
    put = lambda x, y, col: im.putpixel((x % T, y), C(col))
    for x in range(T):
        t = x * 2 * math.pi / T
        if land == 0:
            hang = 15 + round(6 * abs(((x * 5 + 7 * math.sin(t * 3)) % 56) / 28 - 1) ** 1.6)
            for y in range(8, hang + 1):
                put(x, y, "#9af5c4" if y == 8 else "#63e6a0" if y < hang - 2 else "#3fb87c")
            put(x, hang + 1, "#2a7f5c")
            for y in range(hang + 2, hang + 5):
                if y < 28 and (y == hang + 2 or (x + y) % 2 == 0):
                    put(x, y, EDGE[0])
        elif land == 1:
            top = 5 + round(1.5 * math.sin(t * 2) + 1.2 * math.sin(t * 5 + 1))
            sag = 17 + round(3 * math.sin(t * 3 + 2) + 1.5 * math.sin(t * 7))
            for y in range(top, sag + 1):
                put(x, y, "#ffffff" if y < sag - 3 else "#cfe3f5" if y < sag else "#a9c9e8")
            for y in range(sag + 1, min(sag + 4, 28)):
                if y == sag + 1 or (x + y) % 2 == 0:
                    put(x, y, EDGE[1])
        elif land == 2:
            top = 7 + round(1.2 * math.sin(t * 4) + 0.8 * math.sin(t * 9))
            for y in range(top, 15):
                put(x, y, "#fbeebc" if y == top else "#f1dfa6" if y < 13 else "#d9bf82")
            if (x // 3) % 3 == 0:
                put(x, 10 + (x // 9) % 2, "#e2cc90")
            put(x, 15, "#a8703c")
        elif land == 3:
            top = 7 + (1 if (x // 5) % 3 == 0 else 0) - (1 if (x // 7) % 4 == 1 else 0)
            foot = 13 + (x // 4) % 3
            for y in range(top, foot + 1):
                put(x, y, "#a98a90" if y == top else "#86646a" if y < foot - 1 else "#5c444c")
            if x % 19 in (0, 1):
                for y in range(top + 1, foot + 3):
                    put(x, y, "#3a2830")
            put(x, foot + 1, "#1a1016")
        elif land == 4:
            for y in range(8, 16):
                put(x, y, ("#a9b6d0", "#7c8aa6", "#7c8aa6", "#66738e", "#4a5570", "#35e8ff" if x % 16 < 10 else "#12303c", "#0b0f1a", "#0b0f1a")[y - 8])
            if x % 28 == 0:
                for y in range(9, 13):
                    put(x, y, "#4a5570")
        else:
            top = 7 + round(1.3 * math.sin(t * 3 + 1) + 0.7 * math.sin(t * 8))
            foot = 12 + (x // 6) % 2
            for y in range(top, foot + 1):
                put(x, y, "#e0d4b8" if y == top else "#cbbd9f" if y < foot else "#a39474")
            put(x, foot + 1, "#42362d")
    d = ImageDraw.Draw(im)
    if land == 0:
        #  blades of grass, standing up out of the turf
        x = 1
        while x < T - 1:
            tall = rnd.choice((2, 3, 3, 4, 5, 6, 7))
            lean = rnd.choice((-1, 0, 0, 1))
            for i in range(tall):
                put(x + (lean if i >= tall - 2 and tall > 3 else 0), 8 - 1 - i, "#9af5c4" if i == tall - 1 else "#63e6a0" if i > 1 else "#4fcf8f")
            x += rnd.choice((2, 3, 3, 4, 5))
    if land == 1:
        for gx, gy in ((14, 9), (51, 8), (83, 10), (101, 8)):
            d.point([(gx, gy), (gx + 1, gy), (gx, gy + 1)], fill=C("#dff0ff"))
    if land == 5:
        for sx in (9, 37, 58, 90):
            tall = rnd.randint(4, 7)
            d.line([(sx, 8), (sx + rnd.choice((-2, 1, 2)), 8 - tall)], fill=C("#8f7f5e"))
    return im


def wall(land):
    """The ground's side, where it stands over lower ground or a pit: its left one (its outside at the left)."""
    im = new(12, T)
    rnd = random.Random(700 + land)
    col = EDGE[land]
    jut = 0
    for y in range(T):
        if land != 4 and y % 5 == 0:
            jut = rnd.choice((0, 0, 1, 1, 2))
        w = 3 if land == 4 else 2 + jut
        for x in range(w):
            im.putpixel((x, y), C(lit(col, 0.18) if x == 0 else col))
        for x in range(w, w + 3):
            if (x + y) % 2 == 0:
                im.putpixel((x, y), C(lit(col, -0.12)))
        if land == 4 and y % 28 == 14:
            for x in range(3):
                im.putpixel((x, y), C("#35e8ff"))
    return im


def ledge(land):
    """A ledge in the air: the same stuff, thin, with its corners off, and things hanging under it."""
    w = T + 24
    body = new(w, 34)
    d = ImageDraw.Draw(body)
    d.rounded_rectangle([0, 8, w - 1, 27], 7, fill=C(SOIL[land]))
    src = fill(land, 0)
    for y in range(9, 28):
        for x in range(w):
            if solid(body, x, y):
                body.putpixel((x, y), src.getpixel(((x - 12) % T, (y * 3) % T)))
    rim(body, lit(EDGE[land], -0.25), 0, 1, 2)
    rim(body, EDGE[land], -1, 0, 2)
    rim(body, EDGE[land], 1, 0, 2)
    top = cap(land)
    mask = Image.new("L", (w, 34), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, w - 1, 40], 7, fill=255)
    lay = new(w, 34)
    for ox in (-100, 12, 124):
        lay.alpha_composite(top, (ox, 0)) if ox >= 0 else lay.alpha_composite(top.crop((100, 0, T, 28)), (0, 0))
    lay.putalpha(Image.composite(lay.getchannel("A"), Image.new("L", (w, 34), 0), mask))
    body.alpha_composite(lay)
    d = ImageDraw.Draw(body)
    rnd = random.Random(800 + land)
    for n in range(9):
        x = 12 + (n * 13 + rnd.randint(0, 5)) % T
        if land == 0:
            d.line([(x, 27), (x + rnd.choice((-1, 0, 1)), 27 + rnd.randint(2, 6))], fill=C("#5a8a6a"))
        elif land == 1:
            tall = rnd.randint(3, 6)
            d.polygon([(x - 1, 27), (x + 1, 27), (x, 27 + tall)], fill=C("#eaf7ff"))
        elif land == 3 and n % 2:
            d.line([(x, 27), (x, 27 + rnd.randint(2, 5))], fill=C("#ff6a2a"))
        elif land == 4 and n % 3 == 0:
            d.rectangle([x, 27, x + 1, 28], fill=C("#ff2bd6"))
        elif land == 5 and n % 3 == 0:
            d.line([(x, 27), (x + 1, 31)], fill=C("#e9dfc6"))
        elif land == 2 and n % 2:
            d.point([(x, 28)], fill=C("#b97c48"))
    return body


def everything():
    """Every picture, by name: a list of them for each (its variants, or the pictures it goes through)."""
    return {
        "SUN": [sun()], "MOON": [moon()], "CITY_SUN": [city_sun()], "SIGIL": [sigil()],
        "CLOUD": [cloud(0), cloud(1)],
        "FAR_TOWER": [far_tower(v, b) for v in range(3) for b in (False, True)],
        "MOUNTAIN": [mountain(k) for k in range(4)],
        "HILL": [hill(l) for l in range(6)],
        "TREE": [tree(0), tree(1)], "FIR": [fir(0), fir(1)], "SAGUARO": [saguaro(0), saguaro(1)],
        "SPIKE_UP": [spike(0, 0), spike(1, 0)], "SPIKE_DOWN": [spike(0, 1), spike(1, 1)],
        "TOWER": [tower(v, dim) for v in range(2) for dim in (False, True)],
        "SKULL": [skull()], "RIBS": [ribs()],
        "STONE": [stone(s, dim) for s in range(2) for dim in (False, True)],
        "CROSS": [cross(False), cross(True)],
        "TOOTH": [tooth(0), tooth(1), tooth(2)],
        "FILL": [fill(l, f) for l in range(6) for f in range(2)],
        "CAP": [cap(l) for l in range(6)],
        "WALL": [wall(l) for l in range(6)],
        "LEDGE": [ledge(l) for l in range(6)],
        #  the Bone Dragon, at the end of the Barrens (make_dragon.py)
        **__import__("make_dragon").everything(),
    }


def pack(pictures, x0, width):
    """Lay them out in rows from x0, `width` across, tallest first: where each is (left, top, width, height), and how far down they go."""
    order = sorted(((name, i, im) for name, ims in pictures.items() for i, im in enumerate(ims)), key=lambda e: -e[2].height)
    where = {name: [None] * len(ims) for name, ims in pictures.items()}
    x, y, row = 0, 0, 0
    for name, i, im in order:
        if x + im.width > width:
            x, y, row = 0, y + row + 2, 0
        where[name][i] = (x0 + x, y, im.width, im.height)
        x += im.width + 2
        row = max(row, im.height)
    return where, y + row
