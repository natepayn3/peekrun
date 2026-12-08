"""The Bone Dragon's head, as detailed pixel art at the size it is seen: its skull (without the lower jaw) and its lower jaw, and the great
spikes its slam sends along the ground. make_dragon.py hands them on with the rest of the dragon.

The pictures are not drawn pixel by pixel but built the way bone is: plate by plate (the snout, the ridge along it, the bar under the eye,
the heavy brow, the cranium, horns, a crown of spikes, teeth), each shaded as a rounded thing lit from the upper left. A plate's roundness
comes from how far each of its pixels is from its edge; the light falls on that, darker down the plate, and each plate casts a shadow on
what is under it. The light is then put into a ramp of colours that goes from cool purple-brown in the shadows to warm ivory in the light,
dithered where one colour gives way to the next, and roughened a little so the bone looks old. Holes (its eye socket, the holes in front
of and behind it, its nostril, the hole in its jaw) are lit the other way round: dark and deep, with the far wall catching the light. Then
grooves, cracks, old blood on its front teeth, and a dark line round it all.

The skull and the jaw share one space, SKULL_W by SKULL_H, with the hinge of the jaw at HINGE: the game turns the skull up (and the jaw a
little down) about it to open the mouth, and draws the inside of the mouth between them itself. The jaw's picture is only its own rows of
that space, from JAW_TOP down.
"""
import math

import numpy as np
from PIL import Image, ImageDraw

SKULL_W, SKULL_H = 470, 330
HINGE = (384, 240)
JAW_TOP = 196
#  where the coal of its eye goes, in this space (the middle of the socket), and the middle of its open mouth
EYE = (306, 166)
MOUTH = (150, 236)
#  the spikes' picture
SPIKES_W, SPIKES_H = 76, 92
#  its hand: its picture (its bottom row on the ground, its left edge under the tip of its snout)
CLAW_W, CLAW_H = 296, 98

LIGHT = np.array([-0.55, -0.78, 0.55])
LIGHT = LIGHT / np.linalg.norm(LIGHT)

#  the ramps: dark to light
BONE = ["#140e14", "#22171d", "#332329", "#463334", "#5c4640", "#755c50", "#8e7562", "#a88f76", "#c1a98c", "#d8c3a3", "#ead9ba", "#f8ecd2"]
TOOTH = ["#24191b", "#4e3e3a", "#7e6d5f", "#ac9c84", "#d3c6a8", "#ece3c9", "#fbf7e9"]
HOLE = ["#040205", "#0b060a", "#140c10", "#201418", "#30201f", "#45312b", "#5e4636", "#7a5f48"]
OUT = "#0e090d"
STAIN = ["#3a0d0c", "#5e1915", "#7e2a1e"]

M_BONE, M_TOOTH, M_HOLE, M_STAIN = 1, 2, 3, 4
RAMPS = {M_BONE: BONE, M_TOOTH: TOOTH, M_HOLE: HOLE, M_STAIN: STAIN}

BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16.0 - 0.47


def rgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def quad(p0, p1, p2, n=24):
    return [((1 - t) ** 2 * p0[0] + 2 * (1 - t) * t * p1[0] + t * t * p2[0], (1 - t) ** 2 * p0[1] + 2 * (1 - t) * t * p1[1] + t * t * p2[1]) for t in [i / n for i in range(n + 1)]]


def erode(m, diag=False):
    e = m.copy()
    e[1:, :] &= m[:-1, :]
    e[:-1, :] &= m[1:, :]
    e[:, 1:] &= m[:, :-1]
    e[:, :-1] &= m[:, 1:]
    if diag:
        e[1:, 1:] &= m[:-1, :-1]
        e[1:, :-1] &= m[:-1, 1:]
        e[:-1, 1:] &= m[1:, :-1]
        e[:-1, :-1] &= m[1:, 1:]
    e[0, :] = e[-1, :] = False
    e[:, 0] = e[:, -1] = False
    return e


def depth(m, r):
    """How far in from its edge each pixel of a shape is, up to r (rounder than a diamond: the steps go by turns four ways and eight)."""
    d = np.zeros(m.shape)
    cur = m.copy()
    for i in range(r):
        if not cur.any():
            break
        d += cur
        cur = erode(cur, diag=i % 2 == 1)
    return d


def blur(a):
    """A light 3 by 3 smoothing."""
    p = np.pad(a, 1, mode="edge")
    return sum(p[1 + dy:p.shape[0] - 1 + dy, 1 + dx:p.shape[1] - 1 + dx] for dy in (-1, 0, 1) for dx in (-1, 0, 1)) / 9.0


class Art:
    """A picture being built: a level of light (0 dark to 1 bright) and a material for every pixel."""

    def __init__(self, w, h, seed):
        self.w, self.h = w, h
        self.lv = np.zeros((h, w))
        self.mat = np.zeros((h, w), np.int8)
        self.rng = np.random.default_rng(seed)
        #  what is drawn can be drawn small and turned (`place`): the heap's fallen skull is the same skull
        self.s, self.turn, self.at = 1.0, 0.0, (0.0, 0.0)
        #  its cracks (their points) and its holes (their masks), kept for the fire that shows through them (`hot`)
        self.cracks, self.holes, self.cracking = [], [], False

    def place(self, s=1.0, turn=0.0, at=(0.0, 0.0)):
        """From here on everything is drawn `s` as big, turned `turn` degrees about the corner, and moved to `at`."""
        self.s, self.turn, self.at = s, math.radians(turn), at

    def tf(self, pts):
        if self.s == 1.0 and self.turn == 0.0 and self.at == (0.0, 0.0):
            return pts
        c, sn = math.cos(self.turn) * self.s, math.sin(self.turn) * self.s
        return [(self.at[0] + c * x - sn * y, self.at[1] + sn * x + c * y) for x, y in pts]

    def rad(self, r):
        return r if self.s == 1.0 else max(2, round(r * self.s))

    def mask(self, pts):
        im = Image.new("L", (self.w, self.h), 0)
        ImageDraw.Draw(im).polygon([(round(x), round(y)) for x, y in self.tf(pts)], fill=255)
        return np.array(im) > 0

    def oval(self, cx, cy, rx, ry):
        if self.s != 1.0 or self.turn != 0.0 or self.at != (0.0, 0.0):
            return self.mask([(cx + rx * math.cos(t / 12 * math.pi), cy + ry * math.sin(t / 12 * math.pi)) for t in range(24)])
        im = Image.new("L", (self.w, self.h), 0)
        ImageDraw.Draw(im).ellipse([cx - rx, cy - ry, cx + rx, cy + ry], fill=255)
        return np.array(im) > 0

    def plate(self, m, r=8, base=0.0, mat=M_BONE, seam=0.16, bulge=3.2, flat=0.12):
        """A rounded plate of bone (or a tooth) over what is there: lit from the upper left, darker down it and along its edge, and casting
        a shadow down and to the right on what it lies on."""
        if not m.any():
            return
        r = self.rad(r)
        d = depth(m, r)
        h = blur(np.sqrt(np.clip(d / r, 0, 1)))
        gy, gx = np.gradient(h)
        n = np.stack([-gx * bulge * r / 4, -gy * bulge * r / 4, np.full(h.shape, 0.6)])
        n /= np.linalg.norm(n, axis=0)
        lam = np.clip(np.tensordot(LIGHT, n, axes=1), -1, 1)
        lv = 0.14 + 0.74 * lam + flat * h + base
        ys = np.nonzero(m.any(axis=1))[0]
        top, bot = ys.min(), ys.max()
        rows = (np.arange(self.h)[:, None] - top) / max(bot - top, 1)
        lv = lv + 0.3 * (0.42 - rows)
        lv[m & ~erode(m)] -= seam
        sh = np.zeros_like(m)
        sh[4:, 3:] = m[:-4, :-3]
        sh &= ~m & (self.mat > 0)
        self.lv[sh] -= 0.17
        self.lv[m] = lv[m]
        self.mat[m] = mat

    def hole(self, m, r=12, base=0.0):
        """A hole in the bone: dark, deeper in the middle, its far wall (the lower right, which faces the light) lit."""
        if not m.any():
            return
        self.holes.append(m)
        r = self.rad(r)
        d = depth(m, r)
        h = blur(np.clip(d / r, 0, 1))
        gy, gx = np.gradient(h)
        g = np.hypot(gx, gy) + 1e-6
        wall = np.clip((gx * LIGHT[0] + gy * LIGHT[1]) / g, -1, 1)
        lv = 0.95 * np.clip(wall, 0, 1) * (1 - h) ** 1.3 + 0.12 * (1 - h) - 0.04 + base
        self.lv[m] = lv[m]
        self.mat[m] = M_HOLE

    def darken(self, pts, k=0.3, width=1, lip=0.12):
        """A crack or a groove: a dark line on the bone, with a lit lip under it."""
        im = Image.new("L", (self.w, self.h), 0)
        pts = self.tf(pts)
        if self.cracking:
            self.cracks.append(pts)
        ImageDraw.Draw(im).line([(round(x), round(y)) for x, y in pts], fill=255, width=width)
        line = np.array(im) > 0
        under = np.zeros_like(line)
        under[1:, 1:] = line[:-1, :-1]
        bone = self.mat == M_BONE
        self.lv[under & ~line & bone] += lip
        self.lv[line & bone] -= k

    def crack(self, x, y, steps, heading, k=0.32):
        """A crack that wanders from (x, y), now and then forking."""
        pts = [(x, y)]
        a = heading
        self.cracking = True
        for _ in range(steps):
            a += self.rng.uniform(-0.6, 0.6)
            x += math.cos(a) * self.rng.uniform(2.5, 5.0)
            y += math.sin(a) * self.rng.uniform(2.5, 5.0)
            pts.append((x, y))
            if self.rng.random() < 0.12:
                b = a + self.rng.choice([-1.1, 1.1])
                self.darken([(x, y), (x + math.cos(b) * 6, y + math.sin(b) * 6)], k * 0.8)
        self.darken(pts, k)
        self.cracking = False

    def stain(self, m, amount=0.5):
        """Old blood on a tooth: some of its pixels, more towards its tip."""
        ys, xs = np.nonzero(m)
        if len(ys) == 0:
            return
        top, bot = ys.min(), ys.max()
        for y, x in zip(ys, xs):
            t = (y - top) / max(bot - top, 1)
            if self.rng.random() < amount * t * t:
                self.mat[y, x] = M_STAIN
                self.lv[y, x] = self.lv[y, x] * 0.8

    def image(self, rough=0.016, crop=None):
        """The picture: each material's light put into its ramp, dithered and roughened, and a dark line round all of it."""
        h, w = self.lv.shape
        noise = self.rng.normal(0, 1, (h // 2 + 2, w // 2 + 2))
        noise = blur(np.kron(noise, np.ones((2, 2)))[:h, :w]) * rough * 2.0
        pits = (self.rng.random((h, w)) < 0.008) * -0.12
        bayer = np.tile(BAYER, (h // 4 + 1, w // 4 + 1))[:h, :w]
        out = np.zeros((h, w, 4), np.uint8)
        for mat, ramp in RAMPS.items():
            m = self.mat == mat
            if not m.any():
                continue
            lv = self.lv + (noise + pits if mat == M_BONE else noise * 0.4)
            n = len(ramp)
            idx = np.clip(np.floor(lv * (n - 1) + 0.5 + bayer * 0.45), 0, n - 1).astype(int)
            cols = np.array([rgb(c) for c in ramp], np.uint8)
            out[m, :3] = cols[idx[m]]
            out[m, 3] = 255
        solid = self.mat > 0
        ring = ~solid & ~erode(~solid)
        ring[0, :] = ring[-1, :] = False
        ring[:, 0] = ring[:, -1] = False
        out[ring, :3] = rgb(OUT)
        out[ring, 3] = 255
        im = Image.fromarray(out, "RGBA")
        return im.crop(crop) if crop else im


# ── shapes ──

def band(line, w0, w1):
    """A curved band along `line`, w0 wide at its start and w1 at its end (a horn, a ridge, a bone)."""
    left, right = [], []
    n = len(line) - 1
    for i, (x, y) in enumerate(line):
        a, b = line[max(i - 1, 0)], line[min(i + 1, n)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        k = math.hypot(dx, dy) or 1
        nx, ny = -dy / k, dx / k
        w = (w0 + (w1 - w0) * i / max(n, 1)) / 2
        left.append((x + nx * w, y + ny * w))
        right.append((x - nx * w, y - ny * w))
    return left + right[::-1]


def spike(base, tip, w, bend=0.0):
    """A spike from a base (its middle) to a tip, w wide at the base, bent a little to one side."""
    bx, by = base
    tx, ty = tip
    dx, dy = tx - bx, ty - by
    k = math.hypot(dx, dy) or 1
    nx, ny = -dy / k, dx / k
    mid = (bx + dx * 0.55 + nx * bend, by + dy * 0.55 + ny * bend)
    return [(bx + nx * w / 2, by + ny * w / 2), (mid[0] + nx * w * 0.22, mid[1] + ny * w * 0.22), (tx, ty), (mid[0] - nx * w * 0.22, mid[1] - ny * w * 0.22),
            (bx - nx * w / 2, by - ny * w / 2)]


def tooth(x, y, length, w, down=True, hook=0.0):
    """A tooth from its root at (x, y), down (or up), a little hooked."""
    s = 1 if down else -1
    return [(x - w / 2, y), (x + w / 2, y), (x + w * 0.2 + hook * 0.5, y + s * length * 0.6), (x + hook, y + s * length), (x - w * 0.25 + hook * 0.4, y + s * length * 0.7)]


# ── the skull ──

def skull(seed=11):
    a = Art(SKULL_W, SKULL_H, seed)
    build_skull(a)
    return a.image()


def build_skull(a, far=True):
    #  the teeth of its far side, seen between the near ones: darker, and a little ahead of them
    if far:
        for i in range(14):
            x = 60 + i * 22
            ln = [15, 21, 12, 18, 13, 20, 11][i % 7]
            a.plate(a.mask(tooth(x, 231 + x / 90, ln, 9 + ln * 0.1, hook=ln * 0.12)), r=3, mat=M_TOOTH, seam=0.2, bulge=2.0, base=-0.42)
    #  behind it all: the far horn, and great spikes swept back along the top of its head (the far ones darker)
    far = quad((350, 80), (392, 40), (408, 0), 26)
    a.plate(a.mask(band(far, 30, 5)), r=8, base=-0.2)
    crown = [((306, 92), (300, 34), 22), ((342, 70), (350, 10), 26), ((384, 58), (408, 6), 26), ((424, 66), (456, 22), 24), ((454, 96), (468, 70), 18)]
    for b, t, w in crown:
        a.plate(a.mask(spike((b[0] + 7, b[1] + 4), (t[0] + 9, t[1] + 6), w * 0.85, 4)), r=5, base=-0.24)
    for b, t, w in crown:
        a.plate(a.mask(spike(b, t, w, 5)), r=6, base=-0.04)
    #  spikes off the back of its cheek
    for b, t, w in (((440, 214), (468, 244), 18), ((458, 180), (469, 196), 12), ((414, 238), (440, 270), 15)):
        a.plate(a.mask(spike(b, t, w, -3)), r=4, base=-0.1)
    #  the cranium: the great dome at the back of its head
    a.plate(a.mask([(286, 94), (326, 70), (372, 56), (412, 58), (444, 76), (462, 108), (466, 150), (456, 196), (430, 230), (400, 246), (380, 244),
                    (350, 228), (332, 200), (330, 140), (308, 112)]), r=16, base=0.03)
    #  the snout, long and heavy, and the ridge along the top of it
    a.plate(a.mask([(10, 214), (14, 192), (34, 174), (80, 156), (136, 138), (190, 122), (230, 112), (252, 130), (246, 180), (252, 236), (190, 238),
                    (120, 236), (60, 234), (18, 230)]), r=15)
    a.plate(a.mask(band(quad((18, 198), (120, 146), (256, 102), 30), 16, 28)), r=8, base=0.07)
    #  the bone between snout and eye, and the cheek bar under its eye back to the hinge
    a.plate(a.mask([(222, 116), (262, 94), (300, 86), (314, 120), (284, 142), (254, 160), (244, 200), (254, 238), (232, 236), (236, 180)]), r=11)
    a.plate(a.mask([(232, 206), (280, 196), (326, 192), (372, 200), (406, 218), (420, 242), (386, 250), (350, 238), (300, 232), (240, 242)]), r=10,
            base=0.04)
    #  the holes: in front of its eye, its eye, behind its eye, its nostril, and one in the top of its head
    a.hole(a.mask([(184, 176), (222, 146), (250, 152), (252, 194), (222, 208), (190, 202)]), r=13)
    a.hole(a.mask([(258, 166), (280, 138), (318, 126), (346, 134), (356, 166), (340, 194), (302, 204), (268, 192)]), r=18)
    a.hole(a.mask([(366, 136), (400, 120), (432, 132), (442, 180), (416, 206), (382, 198)]), r=14)
    a.hole(a.mask([(26, 198), (50, 184), (70, 188), (60, 202), (34, 206)]), r=6)
    a.hole(a.mask([(372, 86), (404, 78), (426, 92), (398, 104)]), r=7, base=0.05)
    #  the bar of bone between its eye and the hole behind it, and its brow: a heavy ridge that comes down hard over the front of its eye
    #  (it scowls), with spikes along it
    a.plate(a.mask(band(quad((344, 100), (362, 160), (350, 220), 20), 24, 20)), r=8, base=0.02)
    a.plate(a.mask(band(quad((226, 180), (272, 112), (378, 106), 26), 36, 22)), r=10, base=0.1)
    for b, t, w in (((252, 146), (236, 112), 14), ((282, 120), (274, 82), 16), ((316, 110), (318, 70), 16), ((350, 110), (362, 76), 13)):
        a.plate(a.mask(spike(b, t, w, 3)), r=5, base=0.05)
    #  the near horn: from the back of its head, up and swept back, ridged
    hm = band(quad((392, 100), (446, 64), (462, 0), 30), 36, 6)
    a.plate(a.mask(hm), r=10, base=0.03)
    for i in range(3, 28, 3):
        a.darken([hm[i], hm[len(hm) - 1 - i]], 0.22)
    #  grooves and cracks
    a.darken(quad((34, 222), (140, 210), (246, 218)), 0.2)
    a.darken(quad((256, 226), (330, 214), (404, 236)), 0.2)
    a.darken(quad((300, 98), (380, 70), (450, 96)), 0.14)
    for x, y, n, h in ((100, 170, 9, 1.4), (170, 150, 8, 1.2), (214, 196, 7, 2.2), (390, 70, 9, 1.9), (448, 150, 9, 1.8), (330, 206, 6, 0.3),
                       (284, 108, 5, 0.2), (130, 216, 6, -0.4), (420, 214, 5, 2.6)):
        a.crack(x, y, n, h)
    #  its teeth: long and uneven down from the edge of its upper jaw, a great hooked fang near the tip of its snout and another halfway
    lengths = [24, 16, 32, 19, 27, 15, 30, 18, 25, 14, 22, 12, 18, 11, 14]
    for i, ln in enumerate(lengths):
        x = 48 + i * 22 + (4 if i % 3 == 1 else 0)
        if x > 360:
            break
        m = a.mask(tooth(x, 233 + x / 90, ln + 3, 11 + ln * 0.13, hook=ln * 0.14))
        a.plate(m, r=3, mat=M_TOOTH, seam=0.24, bulge=2.0)
        if i < 6:
            a.stain(m, 0.55)
    for x, ln, w in ((26, 64, 20), (160, 54, 18)):
        m = a.mask(tooth(x, 230, ln, w, hook=10))
        a.plate(m, r=4, mat=M_TOOTH, seam=0.24, bulge=2.0)
        a.stain(m, 0.8)


def jaw(seed=12):
    """Its lower jaw, shut: in the same space as the skull, only its own rows of it kept (from JAW_TOP down)."""
    a = Art(SKULL_W, SKULL_H, seed)
    build_jaw(a)
    return a.image(crop=(0, JAW_TOP, SKULL_W, SKULL_H))


def build_jaw(a, far=True):
    #  the teeth of its far side, darker, between the near ones
    if far:
        for i in range(14):
            x = 51 + i * 22
            ln = [14, 19, 11, 17, 12, 18][i % 6]
            a.plate(a.mask(tooth(x, 246, ln, 9 + ln * 0.1, down=False, hook=-ln * 0.1)), r=3, mat=M_TOOTH, seam=0.2, bulge=2.0, base=-0.42)
    #  barbs under its chin
    for b, t, w in (((70, 288), (60, 318), 14), ((134, 298), (128, 326), 15), ((204, 302), (202, 329), 15), ((272, 298), (276, 326), 14),
                    ((334, 286), (344, 312), 12)):
        a.plate(a.mask(spike(b, t, w, -2)), r=4, base=-0.08)
    #  its teeth, up from the edge of the jaw (between its upper teeth when it is shut), and a fang at the front
    for i in range(16):
        x = 40 + i * 22
        if x > 350:
            break
        ln = [18, 26, 13, 22, 15, 24, 12, 20][i % 8]
        a.plate(a.mask(tooth(x, 244, ln + 3, 10 + ln * 0.12, down=False, hook=-ln * 0.1)), r=3, mat=M_TOOTH, seam=0.24, bulge=2.0)
    m = a.mask(tooth(50, 246, 50, 16, down=False, hook=-8))
    a.plate(m, r=4, mat=M_TOOTH, seam=0.24, bulge=2.0)
    a.stain(m, 0.5)
    #  the jaw: its long bone, the band of bone along its lower edge, and the hole near its hinge
    a.plate(a.mask([(16, 240), (80, 242), (160, 244), (250, 244), (330, 242), (384, 240), (410, 250), (412, 268), (394, 282), (330, 294), (250, 302),
                    (160, 300), (90, 292), (40, 278), (18, 258)]), r=14)
    a.plate(a.mask(band(quad((50, 284), (220, 306), (404, 262), 28), 16, 12)), r=6, base=-0.05)
    a.hole(a.mask([(280, 252), (326, 246), (358, 256), (332, 274), (288, 274)]), r=10)
    a.darken(quad((30, 256), (190, 266), (390, 252)), 0.18)
    for x, y, n, h in ((110, 266, 8, 0.4), (220, 276, 7, -0.2), (380, 262, 6, 2.0)):
        a.crack(x, y, n, h)


def claw(seed=13):
    """Its hand, on the ground under its jaw, holding its head up: the forearm coming down from behind the jaw to the wrist, and four heavy
    fingers splayed forward, their great hooked talons dug into the ground (the bottom row of the picture is the ground)."""
    w, h = CLAW_W, CLAW_H
    a = Art(w, h, seed)
    g = h - 1
    #  the forearm: two bones down from behind its jaw (the far one darker)
    a.plate(a.mask(band(quad((198, 62), (240, 28), (288, -12), 20), 34, 44)), r=12, base=-0.2)
    a.plate(a.mask(band(quad((176, 72), (224, 40), (272, -12), 20), 30, 38)), r=12, base=0.0)
    a.darken(quad((186, 62), (226, 30), (262, -6)), 0.16)
    #  the fingers, from the far one to the near: from the wrist a long bone to the knuckle, two more bones, and a talon hooked down into
    #  the ground
    fingers = [((142, 42), (100, 40), (72, 50), (56, g + 3), 15, -0.26),
               ((136, 56), (90, 58), (58, 68), (36, g + 3), 18, -0.13),
               ((134, 70), (86, 76), (48, 82), (14, g + 3), 20, 0.0),
               ((162, 80), (130, 86), (108, 88), (92, g + 3), 16, 0.07)]
    for k, j, tb, tip, fw, base in fingers:
        m = a.mask(band(quad(tb, (tb[0] - 22, tb[1] + 1), tip, 18), fw * 1.25, 2))
        a.plate(m, r=5, mat=M_TOOTH, seam=0.24, bulge=2.0, base=base)
        a.stain(m, 0.5)
        for p0, p1, ww in (((180, 68), k, fw + 3), (k, j, fw), (j, tb, fw - 2)):
            a.plate(a.mask(band([p0, ((p0[0] + p1[0]) / 2, (p0[1] + p1[1]) / 2 - 2), p1], ww, ww * 0.82)), r=6, base=base)
        for (x, y), r in ((k, fw * 0.72), (j, fw * 0.62)):
            a.plate(a.oval(x, y, r, r * 0.85), r=5, base=base + 0.06)
    #  the wrist, over where the fingers start
    a.plate(a.oval(182, 68, 26, 20), r=10, base=0.04)
    a.plate(a.oval(198, 54, 15, 12), r=6, base=-0.06)
    for x, y, n, hd in ((214, 38, 7, -0.9), (112, 56, 5, 3.0), (176, 70, 5, 0.5), (240, 10, 6, -1.0)):
        a.crack(x, y, n, hd)
    return a.image()


ARM_W, ARM_H, ARM_ELBOW = 96, 160, (42, 126)


def arm(seed=16):
    """Its upper arm, behind its head: the elbow the forearm hangs from (at ARM_ELBOW in the picture: the game puts that on the top of
    the forearm, where it turns), a great knuckle of a joint, and the bone going up and back from it to a shoulder out of sight."""
    a = Art(ARM_W, ARM_H, seed)
    ex, ey = ARM_ELBOW
    #  the far bone, darker, and the near one over it
    a.plate(a.mask(band(quad((ex + 14, ey - 8), (ex + 30, 70), (ex + 46, -10), 20), 34, 40)), r=12, base=-0.3)
    a.plate(a.mask(band(quad((ex, ey - 6), (ex + 10, 66), (ex + 24, -10), 20), 40, 46)), r=14, base=-0.12)
    a.darken(quad((ex + 6, ey - 30), (ex + 14, 60), (ex + 24, 0)), 0.16)
    #  the joint: two knuckles side by side, and a boss of bone over where they meet
    a.plate(a.oval(ex + 16, ey + 2, 24, 21), r=10, base=-0.2)
    a.plate(a.oval(ex - 6, ey, 28, 25), r=12, base=-0.04)
    a.plate(a.oval(ex + 2, ey - 22, 15, 12), r=6, base=-0.1)
    for x, y, n, hd in ((ex + 8, 84, 7, -1.4), (ex - 14, ey - 6, 5, 0.6), (ex + 20, 30, 6, -1.2)):
        a.crack(x, y, n, hd)
    return a.image()


def spikes(rise, seed=14):
    """What its slam sends along the ground: a cluster of great spikes of bone burst out of the earth, `rise` of the way up."""
    w, h = SPIKES_W, SPIKES_H
    a = Art(w, h, seed)
    for x, tall, wide, lean in ((14, 46, 16, -5), (58, 52, 16, 6), (24, 70, 20, -3), (48, 66, 20, 4), (36, 86, 24, 1)):
        t = round(tall * rise)
        if t < 4:
            continue
        a.plate(a.mask(spike((x, h - 4), (x + lean * rise, h - 4 - t), wide, 2)), r=5)
    #  the earth thrown up round their feet
    for x, y, r in ((8, 88, 9), (24, 90, 10), (42, 89, 11), (60, 90, 10), (70, 88, 7)):
        a.plate(a.oval(x, y, r, r * 0.6), r=4, base=-0.12)
    return a.image(rough=0.02)


if __name__ == "__main__":
    import sys
    s, j = skull(), jaw()
    scene = Image.new("RGBA", (SKULL_W + 40, SKULL_H + 120), (205, 176, 131, 255))
    scene.alpha_composite(j, (20, 20 + JAW_TOP))
    scene.alpha_composite(s, (20, 20))
    for i, r in enumerate((0.45, 0.8, 1.0)):
        scene.alpha_composite(spikes(r), (230 + i * 80, SKULL_H + 120 - SPIKES_H - 4))
    scene = scene.resize((scene.width * 2, scene.height * 2), Image.NEAREST)
    scene.save(sys.argv[1] if len(sys.argv) > 1 else "skull.png")
