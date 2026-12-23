#!/usr/bin/env python3
"""Draws peek.png, Peek's sheet of pictures for Peek Run: a pixel-art cat girl in a sailor uniform, 48 x 66 pixels a picture, 48 x 66 pixels a picture.
(And Akane's, the oni who can run in her place once the dragon is beaten: the same poses and faces, among the world's pictures: see `use`.)

Five poses across (0 standing, 1 and 2 running, 3 rising, 4 falling) and ten rows down: her face as it is, happy (a fish), hurt; then as a shark
(a shark's hood with a fin and teeth round her face, a shark's tail), and the shark biting (her mouth wide and full of teeth); then the same five
facing left. Under them, the six pictures of the shark's bite (see `bite`). It also draws the program's icon (peekrun.svg) from the same
picture. Run it again after changing a picture:  python3 make_sprites.py [folder]  (needs Pillow; the game itself does not: both files are kept
beside it; with a folder, they are written there instead, to look at them first).

She is drawn, not typed: each part is a few shapes on the 48 x 66 grid with no smoothing (so every pixel is one of the colours below), back to
front: tail, the hair behind her, legs, body and arms, head, face. A dark outline is put round the whole picture afterwards. Her feet are in the last row but one of each picture.
"""
import math
import os
import sys
from PIL import Image, ImageDraw

SCALE = 1          # (the game shows its pixels as they are)
CW, CH = 48, 66
C = {
    "hair": "#ffb0cc", "hair_d": "#f287ad", "hair_dd": "#d2608c", "hair_l": "#ffd2e2", "hair_ll": "#fff3f7",
    "ear_in": "#ffc4d8", "ear_in_d": "#f79bbb",
    "skin": "#ffeee3", "skin_d": "#f8cbb8", "blush": "#ff9fa9", "blush_l": "#ffc6c8",
    "lash": "#4a2142", "iris_d": "#4a2fb0", "iris": "#7d5cf0", "iris_l": "#c9b8ff", "pupil": "#241445", "white": "#ffffff",
    "mouth": "#c2476b", "mouth_in": "#96203f", "tongue": "#ff8fa8", "tear": "#8fd4ff",
    "shirt": "#ffffff", "shirt_d": "#d3dbee",
    "navy": "#3d4f8f", "navy_d": "#2b396d", "navy_l": "#5a6db3",
    "red": "#ff5c7a", "red_d": "#c23a58", "red_l": "#ff93a6",
    "shoe": "#7a4a3a", "shoe_d": "#553026", "shoe_l": "#a26b56",
    "bell": "#ffd84a", "bell_d": "#d9a520",
    "shark": "#6f93b5", "shark_d": "#557a9c", "shark_dd": "#44627f", "shark_l": "#8fb0cd", "belly": "#d6e8f5",
}
OUTLINE = "#5a2440"        # a dark rose, not black: softer round pastel colours

#  The other girl, Akane, an oni: silver hair cut to her jaw, red eyes, two black horns banded with red, black armour lit with red, and a sword
#  in its scabbard at her hip. She is drawn by the same parts as Peek, pose for pose, in her own colours: the names Peek's parts use, and a
#  few of her own. `use` says which of the two is being drawn.
PEEK_C, PEEK_OUTLINE = dict(C), OUTLINE
ONI_C = dict(C, **{
    "hair_m": "#a5b2d9", "hair": "#bcc7e6", "hair_d": "#8b99c6", "hair_dd": "#5f6d9e", "hair_l": "#e6ecfb", "hair_ll": "#ffffff",
    "skin": "#ffe9dd", "skin_d": "#f0c0ad", "blush": "#ffb4b0", "blush_l": "#ffd3cd",
    "lash": "#2a1626", "iris_d": "#7a0c1c", "iris": "#d81f34", "iris_l": "#ff7466", "pupil": "#3a0512",
    "mouth": "#b8405a", "mouth_in": "#7c1830",
    "navy": "#2e3040", "navy_d": "#1d1e2a", "navy_l": "#ff3b4a",            # her skirt: black plates, a red hem
    "suit": "#2a2c3c", "arm": "#41455a", "arm_d": "#1d1e2a", "arm_l": "#6a6f8a",
    "glow": "#ff3b4a", "glow_l": "#ff9a8c", "gold": "#f2c230", "horn": "#22232e", "horn_l": "#4c4f64", "boot": "#484c62",
})
ONI_OUTLINE = "#1a1422"
WHO = "peek"


def use(who):
    """Who is drawn from here on: "peek" or "oni"."""
    global WHO, OUTLINE
    WHO = who
    C.clear()
    C.update(ONI_C if who == "oni" else PEEK_C)
    OUTLINE = ONI_OUTLINE if who == "oni" else PEEK_OUTLINE


def rgb(name):
    h = C.get(name, name)
    return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5)) + (255,)


SHIFT = 3        # she stands this far right of the middle of her picture: her tail, behind her, needs the room
PAD = 6          # and the picture is drawn with this much to spare each side, cut off at the end


class Pic:
    """A picture being drawn: shapes with no smoothing, in the colours' names. Its numbers are as if she stood in the middle (x 23.5)."""

    def __init__(self, pad=PAD):
        #  (`pad`: how much to spare each side; a swing's pictures keep it all, see `outlined`)
        self.pad = pad
        self.im = Image.new("RGBA", (CW + 2 * pad, CH), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.im)
        self.o = pad + SHIFT
        self.tf = lambda x, y: (x, y)          # where a part's own numbers land in the picture: see picture()

    def px(self, x, y, c):
        x, y = self.tf(x, y)
        x, y = int(round(x)) + self.o, int(round(y))
        if 0 <= x < self.im.width and 0 <= y < CH:
            self.im.putpixel((x, y), rgb(c))

    def get(self, x, y):
        x, y = self.tf(x, y)
        x, y = int(round(x)), int(round(y))
        x = int(x) + self.o
        if 0 <= x < self.im.width and 0 <= y < CH:
            return self.im.getpixel((x, int(y)))
        return (0, 0, 0, 0)

    def rect(self, x0, y0, x1, y1, c):
        (x0, y0), (x1, y1) = self.tf(x0, y0), self.tf(x1, y1)
        self.d.rectangle([round(x0) + self.o, round(y0), round(x1) + self.o, round(y1)], fill=rgb(c))

    def ell(self, x0, y0, x1, y1, c):
        (x0, y0), (x1, y1) = self.tf(x0, y0), self.tf(x1, y1)
        self.d.ellipse([x0 + self.o, y0, x1 + self.o, y1], fill=rgb(c))

    def poly(self, pts, c):
        pts = [self.tf(x, y) for x, y in pts]
        self.d.polygon([(x + self.o, y) for x, y in pts], fill=rgb(c))

    def line(self, pts, c, w=1):
        pts = [self.tf(x, y) for x, y in pts]
        self.d.line([(x + self.o, y) for x, y in pts], fill=rgb(c), width=w)

    def blob(self, x, y, r, c):
        """A round dot of radius r (a half counts)."""
        w = max(int(round(r * 2)), 1)
        x, y = self.tf(x, y)
        x0, y0 = round(x - (w - 1) / 2) + self.o, round(y - (w - 1) / 2)
        self.d.ellipse([x0, y0, x0 + w - 1, y0 + w - 1], fill=rgb(c))

    def limb(self, pts, c, w):
        """A thick bent line with round joints: a leg, an arm, a tail."""
        r = (w - 1) / 2
        pts = [self.tf(x, y) for x, y in pts]
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            n = int(max(abs(x1 - x0), abs(y1 - y0)) * 2) + 1
            for i in range(n + 1):
                x, y = x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n
                self.d.ellipse([round(x - r) + self.o, round(y - r), round(x - r) + self.o + w - 1, round(y - r) + w - 1], fill=rgb(c))

    def outlined(self, tilt=0, keep=False):
        """The picture, cut to its size (or all of it, if `keep`), with a dark outline round what was drawn. `tilt`: the whole of her
        tipped over that many degrees about her feet first (clockwise), pixel for pixel."""
        if tilt:
            self.im = self.im.rotate(-tilt, resample=Image.NEAREST, center=(self.o + 23.5, CH - 3))
        out = self.im.copy()
        o = rgb(OUTLINE)
        for y in range(CH):
            for x in range(self.im.width):
                near = ((x + dx, y + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))
                if self.im.getpixel((x, y))[3] == 0 and any(self.im.getpixel(q)[3] for q in near if 0 <= q[0] < self.im.width and 0 <= q[1] < CH):
                    out.putpixel((x, y), o)
        return out if keep else out.crop((self.pad, 0, self.pad + CW, CH))


def along(pts, t):
    """The point a share `t` of the way along a bent line."""
    lens = [math.hypot(b[0] - a[0], b[1] - a[1]) for a, b in zip(pts, pts[1:])]
    want = t * sum(lens)
    for (a, b), l in zip(zip(pts, pts[1:]), lens):
        if want <= l or (a, b) == (pts[-2], pts[-1]):
            k = want / l if l else 0
            return (a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k)
        want -= l


def part(pts, t0, t1):
    """The piece of a bent line between two shares of its length."""
    out = [along(pts, t0)]
    lens = [math.hypot(b[0] - a[0], b[1] - a[1]) for a, b in zip(pts, pts[1:])]
    total, run = sum(lens), 0
    for p, l in zip(pts[1:], lens):
        run += l
        if t0 * total < run < t1 * total:
            out.append(p)
    out.append(along(pts, t1))
    return out


# ── her parts ──
def tail(p, pts, shark):
    if shark:
        #  a shark's: a thick stem, and a forked fin at its end
        p.limb(pts, "shark", 4)
        p.limb(part(pts, 0, 0.6), "shark_d", 2)
        (x, y), (bx, by) = pts[-1], pts[-2]
        ux, uy = x - bx, y - by
        n = math.hypot(ux, uy) or 1
        ux, uy = ux / n, uy / n
        p.poly([(x - ux * 2, y - uy * 2), (x + ux * 3 - uy * 6, y + uy * 3 + ux * 6), (x + ux * 1.5, y + uy * 1.5), (x + ux * 3 + uy * 6, y + uy * 3 - ux * 6)], "shark")
        p.line([(x - ux, y - uy), (x + ux * 2 - uy * 4, y + uy * 2 + ux * 4)], "shark_l")
        return
    #  hers: a plume. Thin where it leaves her, full towards its end, fur standing off it all the way along, its underside in shade, and two
    #  white bands round it
    total = sum(math.hypot(b[0] - a[0], b[1] - a[1]) for a, b in zip(pts, pts[1:]))
    n = int(total * 2)

    def radius(t):
        return 1.8 + 2.4 * min(t / 0.4, 1) - 1.2 * max((t - 0.82) / 0.18, 0)

    def colour(t, k):
        j = t + 0.015 * (k % 3)                                            # two white bands, their edges ragged as fur is
        return "hair_ll" if 0.36 < j < 0.52 or 0.68 < j < 0.84 else "hair"

    for k in range(n + 1):
        t = k / n
        x, y = along(pts, t)
        p.blob(x, y, radius(t), colour(t, k))
    for k in range(n + 1):                                                 # the shade, down the middle of its underside
        t = k / n
        x, y = along(pts, t)
        if colour(t, k) == "hair":
            p.blob(x + 0.6, y + radius(t) * 0.45, radius(t) * 0.45, "hair_d")
    step = max(int(n / (total / 2.6)), 1)
    for k in range(step, n + 1, step):                                     # tufts of fur, a pixel proud of it, one side then the other
        t = k / n
        (x, y), (x2, y2) = along(pts, t), along(pts, min(t + 0.03, 1))
        ux, uy = x2 - x, y2 - y
        m = math.hypot(ux, uy) or 1
        side = 1 if (k // step) % 2 else -1
        r = radius(t) + 0.3
        p.px(x - uy / m * r * side - ux / m, y + ux / m * r * side - uy / m, colour(t, k))
    ex, ey = along(pts, 1)
    p.px(ex, ey, "white")


#  Akane's sword, in its scabbard behind her hip: where its tip is in each pose (it swings as she moves, as Peek's tail does).
SHEATH = {"stand": (4, 59), "run_a": (0, 52), "run_b": (2, 56), "rise": (5, 62), "fall": (1, 45), "wind": (3, 58), "hit": (1, 46), "through": (2, 54)}


def scabbard(p, name, dy):
    """The scabbard: black, a light along its top, a red cord round it and a gold cap on its tip."""
    k = 0
    pts = [(21, 49 + dy), SHEATH[name]]
    pts[1] = (pts[1][0], pts[1][1] + dy)
    p.limb(pts, "arm_d", 3)
    (x0, y0), (x1, y1) = pts
    n = math.hypot(x1 - x0, y1 - y0)
    ux, uy = (x1 - x0) / n, (y1 - y0) / n
    k = 0.2
    while k < 0.86:                                               # the light: on its upper side
        x, y = along(pts, k)
        p.px(x + uy * 1.0, y - ux * 1.0 if ux < 0 else y + ux * 1.0, "arm_l")
        k += 0.5 / n
    x, y = along(pts, 0.45)
    for j in (-1, 0, 1):
        p.px(x - uy * j, y + ux * j, "glow")
    p.blob(x1, y1, 1.5, "gold")


def hilt(p, dy):
    """And its hilt, out in front of her other hip: a guard, and a grip bound in gold and black."""
    p.limb([(28, 47.5 + dy), (36, 44.5 + dy)], "horn", 2)
    for k in (0.3, 0.62, 0.94):
        x, y = along([(28, 47.5 + dy), (36, 44.5 + dy)], k)
        p.px(x, y, "gold")
        p.px(x, y + 1, "gold")
    p.line([(28, 45 + dy), (28, 49 + dy)], "arm_l")


def back_hair(p, dy, sway=0):
    """The hair behind her: to her shoulders, a lock down each side with its end turning in, and what shows beside her neck. `sway` blows the
    ends back as she runs."""
    if WHO == "oni":
        #  her pony tail: a small one, tied high at the back with a red band, seen past the side of her head; its end blows back as she runs
        tie = (9, 12 + dy)
        sw = max(-1.2, min(sway, 1.2))                                     # (it is short: it does not fly as far as the rest)
        pony = [tie, (5 - sw * 0.5, 9.5 + dy), (1.5 - sw * 1.2, 12 + dy), (0.5 - sw * 2, 19 + dy), (2 - sw * 2.6, 26 + dy)]
        n = 56
        fat = lambda t: 1.2 + 1.2 * min(t / 0.25, 1) - 1.6 * max((t - 0.45) / 0.55, 0)
        for k in range(n + 1):
            x, y = along(pony, k / n)
            p.blob(x, y, fat(k / n), "hair")
        for k in range(8, n + 1):
            x, y = along(pony, k / n)
            p.blob(x + 0.9, y + 0.6, fat(k / n) * 0.5, "hair_d")
        for k in range(6, 34, 2):
            x, y = along(pony, k / n)
            p.px(x - 1, y - fat(k / n) * 0.55, "hair_l")
        p.rect(7, 10 + dy, 8, 13 + dy, "glow")
        p.px(7, 10 + dy, "glow_l")
        #  the rest is short, above her shoulders, and cut in layers, each a shade lighter than the one under it and ending in points of
        #  its own: behind her neck the nape of it, in shade; over that a lock down each side to just above her shoulders; over those a
        #  shorter layer, in two points; (and, drawn with her head, the shortest: a lock beside each cheek, to her jaw). It blows back as she runs
        back = [(13, 30 + dy), (34, 30 + dy), (35 - sway, 36 + dy), (31 - sway * 1.4, 39 + dy), (27 - sway * 1.2, 37 + dy),
                (23.5 - sway * 1.4, 39.5 + dy), (20 - sway * 1.2, 37 + dy), (16 - sway * 1.4, 39 + dy), (12 - sway, 36 + dy)]
        p.poly(back, "hair_d")
        for s in (-1, 1):
            cx = 23.5 + s * 13.5
            lock = [(cx - s * 4, 20 + dy), (cx + s * 3.5, 20 + dy), (cx + s * 4.5 - sway * 0.6, 30 + dy), (cx + s * 4.5 - sway, 35 + dy),
                    (cx + s * 3 - sway * 1.5, 38.5 + dy), (cx + s * 0.5 - sway * 1.8, 40 + dy), (cx - s * 2 - sway * 1.4, 37 + dy),
                    (cx - s * 3 - sway * 0.6, 33 + dy)]
            p.poly(lock, "hair_m")
            p.line([(cx - s * 1 - sway * 1.2, 35 + dy), (cx - s * 0.5 - sway * 1.6, 38 + dy)], "hair_d")
            p.line([(cx + s * 3 - sway * 0.9, 34 + dy), (cx + s * 2.5 - sway * 1.4, 37 + dy)], "hair")
        for s in (-1, 1):
            cx = 23.5 + s * 13.5
            #  (the shadow the shorter layer casts on the one under it, then the layer itself)
            for lift, col in ((1.4, "hair_d"), (0, "hair")):
                layer = [(cx - s * 4, 20 + dy), (cx + s * 4, 20 + dy), (cx + s * 6 - sway * 0.4, 28 + dy), (cx + s * 7 - sway * 0.8, 34 + dy + lift),
                         (cx + s * 3.5 - sway * 0.6, 31 + dy + lift), (cx + s * 1.5 - sway, 36 + dy + lift), (cx - s * 1 - sway * 0.6, 32 + dy + lift),
                         (cx - s * 3 - sway * 0.3, 30 + dy)]
                p.poly(layer, col)
            p.line([(cx + s * 4.5 - sway * 0.3, 24 + dy), (cx + s * 5.5 - sway * 0.6, 32 + dy)], "hair_l")
            p.line([(cx + s * 1 - sway * 0.4, 28 + dy), (cx + s * 1.5 - sway * 0.8, 34 + dy)], "hair_d")
        return
    for s in (-1, 1):
        cx = 23.5 + s * 13.5
        lock = [(cx - s * 4, 20 + dy), (cx + s * 3.5, 20 + dy), (cx + s * 4.5 - sway, 33 + dy), (cx + s * 4 - sway * 1.5, 40 + dy),
                (cx + s * 1 - sway * 2.5, 44 + dy), (cx - s * 2 - sway * 2, 41 + dy), (cx - s * 2.5 - sway, 33 + dy)]
        p.poly(lock, "hair")
        #  the inside of the lock in shade, a strand of light down its outside, its end darker where it turns under
        p.line([(cx - s * 2 - sway * 0.5, 31 + dy), (cx - s * 1.5 - sway * 2, 41 + dy)], "hair_d")
        p.line([(cx - s * 1.5 - sway * 2, 42 + dy), (cx + s * 1 - sway * 2.5, 44 + dy)], "hair_d")
        p.line([(cx + s * 0.5 - sway * 1.2, 35 + dy), (cx + s * 0.5 - sway * 2, 41 + dy)], "hair_d")
        p.line([(cx + s * 2.5 - sway * 0.3, 26 + dy), (cx + s * 3 - sway, 37 + dy)], "hair_l")
    p.rect(17, 34 + dy, 30, 39 + dy, "hair_d")


def leg(p, pts, toe=1, shark=False):
    """A leg from the hip down: bare at the top, a white sock with a navy band, and a shoe (its toe to the side `toe`)."""
    if WHO == "oni":
        #  hers: black, in shade down its far side, a plate on the knee, and a boot with a pale toe
        p.limb(pts, "suit", 4)
        p.limb([(x + 1.5, y) for x, y in part(pts, 0.15, 1)], "arm_d", 1)
        p.limb(part(pts, 0.42, 0.62), "arm_l", 3)
        x, y = pts[-1]
        x, y = round(x), round(y)
        p.rect(x - 2, y - 1, x + 2 + toe, y + 1, "boot")
        p.rect(x - 2, y + 1, x + 2 + toe, y + 1, "arm_d")
        p.px(x + toe, y - 1, "hair")
        p.px(x + toe, y, "hair_d")
        return
    p.limb(pts, "skin", 4)
    p.limb(part(pts, 0.3, 1), "shirt", 4)
    p.limb([(x + 1.5, y) for x, y in part(pts, 0.45, 1)], "shirt_d", 1)
    bx, by = along(pts, 0.36)
    bx, by = round(bx - 1.5), round(by)
    for x in range(bx, bx + 4):                                    # the band round the top of the sock
        if p.get(x, by) == rgb("shirt") or p.get(x, by) == rgb("shirt_d"):
            p.px(x, by, "navy")
    x, y = pts[-1]
    x, y = round(x), round(y)
    p.rect(x - 2, y - 1, x + 2 + toe, y + 1, "shoe")
    p.rect(x - 2, y + 1, x + 2 + toe, y + 1, "shoe_d")
    p.px(x + toe, y - 1, "shoe_l")
    p.px(x - 2 if toe > 0 else x + 2, y - 1, "shoe_d")


def arm(p, pts):
    """An arm from the shoulder: a short white sleeve with a navy cuff, then her arm, and a cat's paw for a hand: a white mitt, a pink pad."""
    if WHO == "oni":
        #  hers: armour to the wrist, a plate on the shoulder with a red light in it, and a black glove
        p.limb(pts, "arm", 3)
        p.limb(part(pts, 0, 0.34), "arm_l", 5)
        sx, sy = along(pts, 0.16)
        p.px(sx, sy, "glow")
        p.limb(part(pts, 0.8, 1), "horn", 4)
        wx, wy = along(pts, 0.72)
        p.px(wx, wy, "glow")
        p.px(wx + 1, wy, "glow")
        return
    p.limb(pts, "skin", 3)
    p.limb(part(pts, 0.78, 1), "white", 5)
    hx, hy = pts[-1]
    p.rect(round(hx) - 1, round(hy), round(hx), round(hy) + 1, "blush")
    wx, wy = along(pts, 0.8)
    p.px(wx, wy, "hair")                                           # its cuff, pink
    p.limb(part(pts, 0, 0.4), "shirt", 4)
    cx, cy = along(pts, 0.4)
    nx, ny = along(pts, 0.5)
    #  the cuff: the last of the sleeve, in navy, across the arm
    ux, uy = nx - cx, ny - cy
    n = math.hypot(ux, uy) or 1
    for k in (-1.5, -0.5, 0.5, 1.5):
        x, y = round(cx - uy / n * k), round(cy + ux / n * k)
        if p.get(x, y) == rgb("shirt"):
            p.px(x, y, "navy")


def body(p, dy, skirt=0, lift=0):
    """Her neck, shirt, collar, ribbon and skirt. `skirt` widens the skirt (as she falls), `lift` raises its hem."""
    p.rect(21, 35 + dy, 26, 37 + dy, "skin_d")
    if WHO == "oni":
        return armour(p, dy, skirt, lift)
    #  the shirt, in shade down its far side and under the collar
    p.poly([(17, 37 + dy), (30, 37 + dy), (31, 46 + dy), (16, 46 + dy)], "shirt")
    p.line([(30, 39 + dy), (31, 46 + dy)], "shirt_d")
    p.line([(18, 44 + dy), (29, 44 + dy)], "shirt_d")
    #  the sailor collar: navy over her shoulders to a point, a white stripe just inside its edge, and the V of her neck
    p.poly([(16, 36 + dy), (31, 36 + dy), (31, 39 + dy), (24, 44 + dy), (23, 44 + dy), (16, 39 + dy)], "navy")
    p.line([(17, 39 + dy), (23, 43 + dy)], "white")
    p.line([(30, 39 + dy), (24, 43 + dy)], "white")
    p.line([(16, 38 + dy), (16, 39 + dy)], "navy_d")
    p.line([(31, 38 + dy), (31, 39 + dy)], "navy_d")
    p.poly([(21, 36 + dy), (26, 36 + dy), (24, 39 + dy), (23, 39 + dy)], "skin")
    p.line([(21, 36 + dy), (26, 36 + dy)], "skin_d")
    #  a cat's collar: a red band at her throat, and a gold bell
    p.rect(20, 37 + dy, 27, 38 + dy, "red")
    p.rect(22, 38 + dy, 25, 41 + dy, "bell")
    p.rect(22, 41 + dy, 25, 41 + dy, "bell_d")
    p.px(25, 40 + dy, "bell_d")
    p.px(22, 38 + dy, "red")
    p.px(25, 38 + dy, "red")
    p.px(23, 39 + dy, "white")
    p.rect(23, 40 + dy, 24, 40 + dy, "lash")
    #  the ribbon: a bow, its knot, and two tails
    kx, ky = 23, 43 + dy
    p.poly([(kx, ky), (kx - 3, ky - 2), (kx - 3, ky + 1)], "red")
    p.poly([(kx + 1, ky), (kx + 4, ky - 2), (kx + 4, ky + 1)], "red")
    p.px(kx - 3, ky + 1, "red_d")
    p.px(kx + 4, ky + 1, "red_d")
    p.px(kx - 2, ky - 1, "red_l")
    p.px(kx + 3, ky - 1, "red_l")
    p.line([(kx - 1, ky + 1), (kx - 1, ky + 3)], "red_d")
    p.line([(kx + 2, ky + 1), (kx + 2, ky + 3)], "red_d")
    p.rect(kx, ky - 1, kx + 1, ky + 1, "red_d")
    p.px(kx, ky - 1, "red")
    pleats(p, dy, skirt, lift)


def armour(p, dy, skirt, lift):
    """Akane's: a black cuirass with a high collar, a lighter plate across the chest, red lights in it, the sword's hilt at her hip, a skirt of
    plates with a red hem and a gold buckle."""
    p.poly([(17, 37 + dy), (30, 37 + dy), (31, 46 + dy), (16, 46 + dy)], "suit")
    p.line([(30, 39 + dy), (31, 46 + dy)], "arm_d")
    p.poly([(17, 38 + dy), (30, 38 + dy), (29, 42 + dy), (18, 42 + dy)], "arm")
    p.line([(18, 38 + dy), (29, 38 + dy)], "arm_l")
    p.rect(20, 36 + dy, 27, 38 + dy, "arm_d")
    p.line([(21, 36 + dy), (26, 36 + dy)], "arm_l")
    #  the lights: one at her throat, and a slit each side of her chest
    p.rect(23, 39 + dy, 24, 41 + dy, "glow")
    p.px(23, 39 + dy, "glow_l")
    p.line([(18, 41 + dy), (20, 40 + dy)], "glow")
    p.line([(29, 41 + dy), (27, 40 + dy)], "glow")
    p.line([(18, 44 + dy), (29, 44 + dy)], "arm_d")
    hilt(p, dy)
    pleats(p, dy, skirt, lift)
    p.rect(23, 46 + dy, 24, 47 + dy, "gold")


def pleats(p, dy, skirt, lift):
    #  the skirt: pleated, wider at the hem, a pale line near it
    top, hem = 46 + dy, 52 + dy - lift
    w0, w1 = 7.5, 11.5 + skirt
    for y in range(top, hem + 1):
        k = (y - top) / max(hem - top, 1)
        half = w0 + (w1 - w0) * k
        x0, x1 = round(23.5 - half), round(23.5 + half)
        for x in range(x0, x1 + 1):
            u = (x - 23.5) / half                                  # where across the skirt, -1 to 1
            fold = math.floor((u + 1) * 3.5 + 0.0001)              # seven pleats
            edge = (u + 1) * 3.5 - fold
            c = "navy"
            if edge < 0.2:
                c = "navy_d"
            if y == hem - 1 and c != "navy_d":
                c = "navy_l"
            if y == hem and fold % 2 == 1:
                continue                                           # the hem, stepped by its pleats
            p.px(x, y, c)
    p.rect(16, top, 31, top, "navy_d")                            # the waistband


def head(p, dy, face, shark):
    hy = dy
    cx = 23.5
    if not shark and WHO != "oni":
        #  her ears, a cat's, and what says so first: big, wide apart and pointed, pink inside with tufts of white fluff
        for s in (-1, 1):
            ex = cx + s * 11.5
            p.poly([(ex - s * 8, 12 + hy), (ex + s * 3.5, 1 + hy), (ex + s * 7, 17 + hy)], "hair")
            p.poly([(ex - s * 4, 11 + hy), (ex + s * 3, 3 + hy), (ex + s * 5, 14 + hy)], "ear_in")
            p.line([(ex + s * 3, 4 + hy), (ex + s * 5, 13 + hy)], "ear_in_d")
            p.line([(ex + s * 3.5, 1 + hy), (ex + s * 7, 16 + hy)], "hair_d")
            #  the fluff: three tufts of white fur standing up from its foot
            p.poly([(ex - s * 4, 12 + hy), (ex - s * 2.5, 7 + hy), (ex - s * 0.5, 12 + hy)], "white")
            p.poly([(ex - s * 1.5, 13 + hy), (ex + s * 0.5, 5 + hy), (ex + s * 2, 13 + hy)], "white")
            p.poly([(ex + s * 1, 13 + hy), (ex + s * 3, 8 + hy), (ex + s * 4.5, 14 + hy)], "white")
    #  the hair on her head, then her face in front of it
    p.ell(7, 5 + hy, 40, 35 + hy, "hair")
    #  her face: round cheeks narrowing to a small chin, a little shade down the far side of her jaw
    p.ell(11, 13 + hy, 36, 33 + hy, "skin")
    p.poly([(12, 26 + hy), (35, 26 + hy), (33, 31 + hy), (27, 36 + hy), (20, 36 + hy), (14, 31 + hy)], "skin")
    p.line([(34, 29 + hy), (32, 32 + hy), (27, 36 + hy)], "skin_d")
    p.line([(23, 36 + hy), (26, 36 + hy)], "skin_d")
    #  the fringe: swept across her brow to one side, in shade along its edge
    #  each lock of it: where its tip is, how far down, and how fast it rises to its left and to its right. Swept to one side: long
    #  on the left of each tip, short on the right; and a longer lock framing her face at each side
    tufts = [(11, 6, 0.9, 0.9), (18.5, 3.4, 0.55, 1.8), (26, 5.2, 0.6, 1.8), (33, 4, 0.6, 1.8), (36.5, 6, 0.9, 0.9)]
    base = 17 + hy

    def fringe(x):
        return base + max(d - (tx - x) * bl if x < tx else d - (x - tx) * br for tx, d, bl, br in tufts)

    for x in range(9, 39):
        f = fringe(x)
        for y in range(12 + hy, int(f) + 1):
            if p.get(x, y) == rgb("skin"):
                p.px(x, y, "hair")
        if p.get(x, int(f)) == rgb("hair") and p.get(x, int(f) + 1) == rgb("skin"):
            p.px(x, int(f), "hair_d")
            if p.get(x, int(f) + 2) == rgb("skin"):
                p.px(x, int(f) + 1, "skin_d")                     # and its shadow on her brow
    #  strands, parting from the crown
    for tx, d, _, _ in tufts[1:4]:
        for y in range(11 + hy, int(base + d) - 1):
            x = round(tx + (tx - cx) * 0.06 * (y - 11 - hy) - (1 if tx < cx else 0))
            if p.get(x, y) == rgb("hair") and (y + int(tx)) % 5 != 0:
                p.px(x, y, "hair_d")
    #  the shine on her hair: a band round the crown, broken into strokes, and a spark
    for x in range(12, 36):
        y = round(10.5 + hy + ((x - cx) / 12) ** 2 * 3)
        if x % 5 == 2:
            continue
        for k in (0, 1):
            if p.get(x, y + k) == rgb("hair"):
                p.px(x, y + k, "hair_l")
    for x, y in ((16, 10), (17, 10), (16, 9), (27, 9), (28, 9)):
        if p.get(x, y + hy)[3]:
            p.px(x, y + hy, "hair_ll")
    #  shade under the crown's far side, so her head is round
    for a in range(-60, 50, 3):
        x = cx + 15.8 * math.cos(math.radians(a))
        y = 20 + hy + 14.4 * math.sin(math.radians(a))
        if p.get(round(x), round(y)) == rgb("hair"):
            p.px(x, y, "hair_d")
    if WHO == "oni":
        if shark:
            hood(p, hy)
        else:
            depth(p, hy)
        horns(p, hy, shark)
    elif shark:
        hood(p, hy)
    else:
        #  a lock of hair standing up on her crown
        p.line([(23, 5 + hy), (24, 3 + hy), (26, 2 + hy)], "hair")
        p.px(27, 3 + hy, "hair_d")
        #  the bow by her ear
        bx, by = 37, 15 + hy
        p.poly([(bx, by), (bx - 3, by - 2), (bx - 3, by + 2)], "red")
        p.poly([(bx + 1, by), (bx + 4, by - 2), (bx + 4, by + 2)], "red")
        p.px(bx - 3, by + 2, "red_d")
        p.px(bx + 4, by + 2, "red_d")
        p.px(bx - 2, by - 1, "red_l")
        p.px(bx + 3, by - 1, "red_l")
        p.rect(bx, by - 1, bx + 1, by + 1, "red_d")
        p.px(bx, by - 1, "red_l")
    features(p, hy, face, shark)


def depth(p, hy):
    """Akane's hair, so that it is not flat: silver shows little shade, so it is given more. Strands down the locks beside her face, a
    second, broken band of light lower on the crown, the tips of her fringe dark, and the cut edge of it all in shade."""
    cx = 23.5
    hair = rgb("hair")
    #  the shortest layer: a lock beside each cheek, to her jaw, pointed, the face in its shade
    for s in (-1, 1):
        x0 = cx + s * 12.5
        p.poly([(x0 + s * 1.5, 18 + hy), (x0 - s * 1.5, 18 + hy), (x0 - s * 1.8, 27 + hy), (x0 - s * 0.5, 33 + hy), (x0 + s * 1.5, 28 + hy)], "hair")
        p.line([(x0 - s * 2.6, 22 + hy), (x0 - s * 2.6, 27 + hy), (x0 - s * 1.4, 32 + hy)], "skin_d")
        p.line([(x0 - s * 1.8, 20 + hy), (x0 - s * 1.8, 27 + hy), (x0 - s * 0.5, 33 + hy)], "hair_d")
    #  and the layers on her head: two rows of points each side, a line of shade under each and light on it
    for s in (-1, 1):
        for row, (y0, reach) in enumerate(((19, 4), (25, 5))):
            for n in range(reach):
                x = round(cx + s * (15.5 - n))
                y = y0 + hy + (n % 3) - row
                if p.get(x, y) == hair:
                    p.px(x, y, "hair_d")
                    if p.get(x, y - 1) == hair:
                        p.px(x, y - 1, "hair_l")
    for x in (9, 38):                                                # strands, down each side
        for y in range(19 + hy, 35 + hy):
            if p.get(x, y) == hair and (y + x) % 5 != 0:
                p.px(x, y, "hair_d")
    for x in (10, 37):
        for y in range(21 + hy, 33 + hy):
            if p.get(x, y) == hair and y % 4 == 1:
                p.px(x, y, "hair_l")
    for x in range(13, 35):                                          # the lower band of light
        y = round(14.5 + hy + ((x - cx) / 12) ** 2 * 3)
        if x % 4 in (0, 1) and p.get(x, y) == hair:
            p.px(x, y, "hair_l")
    for x in range(8, 40):                                           # the tips of the fringe, and the foot of every lock
        for y in range(16 + hy, 40 + hy):
            c, under = p.get(x, y), p.get(x, y + 1)
            if c == rgb("hair_d") and under == rgb("skin_d"):
                p.px(x, y, "hair_dd")
    for x in range(-6, 52):
        for y in range(8 + hy, 52 + hy):
            if p.get(x, y) == hair and p.get(x, y + 1)[3] == 0:
                p.px(x, y, "hair_d")
    #  the crown, darker behind the parting
    for x, y in ((22, 7), (23, 7), (24, 8), (23, 8), (25, 7)):
        if p.get(x, y + hy) == hair:
            p.px(x, y + hy, "hair_d")


def katana(turn, frame=112, k=1.0, mid=0):
    """Akane's sword, drawn: `turn` degrees round (0 is straight up), the point `mid` along it from its guard in the middle of the picture
    (0: where she holds it), `k` its size. A grip bound in black and gold, a gold guard, and a long blade, bowed a little, that burns red:
    dark at its back, bright along its edge."""
    im = Image.new("RGBA", (frame, frame), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    a = math.radians(turn)
    ux, uy = math.sin(a), -math.cos(a)
    nx, ny = -uy, ux
    c = frame / 2 - 0.5
    at = lambda s, t: (c + (ux * (s - mid) + nx * t) * k, c + (uy * (s - mid) + ny * t) * k)
    wide = lambda w: max(1, round(w * k))
    bow = lambda s: -0.0028 * (s - 6) ** 2
    blade = [(s, bow(s)) for s in range(6, 45, 3)]
    d.line([at(s, t) for s, t in blade], fill=rgb("#8a0f1e"), width=wide(5), joint="curve")
    d.polygon([at(44, bow(44) - 2.4), at(51, bow(51) - 2.6), at(44, bow(44) + 2.6)], fill=rgb("#8a0f1e"))       # its point
    d.line([at(s, t + 0.7) for s, t in blade] + [at(47, bow(47) - 0.6)], fill=rgb("#ff3b4a"), width=wide(3), joint="curve")
    if k > 0.6:
        d.line([at(s, t + 1.6) for s, t in blade[1:-1]], fill=rgb("#ffb3a6"), width=1)
        d.line([at(s, t + 0.4) for s, t in blade[2:6]], fill=rgb("#fff0ea"), width=1)
    d.line([at(-10, 0), at(4, 0)], fill=rgb("#22232e"), width=wide(4))
    for s in (-8, -4.5, -1, 2.5):
        x, y = at(s, 0)
        r = max(0.5, 1.0 * k)
        d.ellipse([x - r, y - r, x + r, y + r], fill=rgb("#f2c230"))
    d.line([at(5, -4.2), at(5, 4.2)], fill=rgb("#f2c230"), width=wide(2))
    return edged(im, "#1a1422")


def horns(p, hy, shark):
    """Akane's horns: one each side of her brow, rising from her brow and sweeping back over her head to a point (she faces right: back is to the left), leaning out only a little, black with a light down the inner side and two red bands;
    a clip of black metal with a red light at the foot of each, and another in her hair. (Through a shark's hood they stand as they are,
    without the clips.)"""
    cx = 23.5
    foot, tip = (9 if shark else 12) + hy, -4 + hy
    for s in (-1, 1):
        bx = cx + s * 9
        for y in range(foot, tip - 1, -1):
            t = (foot - y) / (foot - tip)
            mid = bx + s * 1.2 * t ** 1.5 - 9 * t ** 2.1
            half = 2.7 * (1 - t) ** 0.8 + 0.35
            x0, x1 = round(mid - half), round(mid + half)
            for x in range(x0, x1 + 1):
                p.px(x, y, "glow" if foot - y in (5, 9) else "horn")
            if x1 > x0 and p.get(x0 if s > 0 else x1, y) == rgb("horn"):
                p.px(x0 if s > 0 else x1, y, "horn_l")
        if not shark:
            p.rect(round(bx - 3.5), foot - 1, round(bx + 3.5), foot + 1, "arm_l")
            p.rect(round(bx - 3.5), foot + 1, round(bx + 3.5), foot + 1, "arm_d")
            p.rect(round(bx - 0.5), foot - 1, round(bx + 0.5), foot, "glow")
    if not shark:
        p.rect(37, 15 + hy, 39, 18 + hy, "horn")
        p.px(38, 16 + hy, "glow")
        p.px(37, 15 + hy, "horn_l")


def hood(p, hy):
    """A shark's hood over her hair: its back fin, small eyes of its own, gills, a pale lip and a row of teeth over her fringe."""
    cx = 23.5
    lip = 15 + hy
    for y in range(0, 37 + hy):
        for x in range(CW):
            c = p.get(x, y)
            if c[3] == 0:
                continue
            inside = ((x - cx) / 12.6) ** 2 + ((y - 25 - hy) / 11.2) ** 2 < 1        # her face and fringe show through
            if y <= lip or (not inside and c in (rgb("hair"), rgb("hair_d"), rgb("hair_l"), rgb("hair_ll")) and y < 34 + hy):
                p.px(x, y, "shark")
    #  the fin on its back, swept behind her
    p.poly([(17, 7 + hy), (20, 0 + hy), (22, 0 + hy), (29, 7 + hy)], "shark")
    p.line([(21, 1 + hy), (27, 6 + hy)], "shark_d")
    p.px(20, 1 + hy, "shark_l")
    #  its back lighter along the top, its sides in shade
    for x in range(12, 36):
        y = round(7.5 + hy + ((x - cx) / 12) ** 2 * 3)
        if p.get(x, y) == rgb("shark") and x % 6 != 3:
            p.px(x, y, "shark_l")
    for a in list(range(-70, 60, 3)):
        x = cx + 15.8 * math.cos(math.radians(a))
        y = 20 + hy + 14.4 * math.sin(math.radians(a))
        if p.get(round(x), round(y)) == rgb("shark"):
            p.px(x, y, "shark_d")
    #  eyes, and gills down each side
    for ex in (13, 34):
        p.rect(ex, 10 + hy, ex + 1, 11 + hy, "lash")
        p.px(ex, 10 + hy, "white")
    for s in (-1, 1):
        for k in range(3):
            gx = round(cx + s * (14 - k * 0.3))
            p.line([(gx, 21 + hy + k * 3), (gx - s, 22 + hy + k * 3)], "shark_dd")
    #  the lip, and the teeth hanging from it
    for x in range(8, 40):
        if p.get(x, lip) == rgb("shark") and abs(x - cx) < 14:
            p.px(x, lip, "belly")
            p.px(x, lip - 1, "belly")
            if p.get(x, lip + 1)[3]:
                k = (x - 10) % 4
                if k in (0, 1, 2):
                    p.px(x, lip + 1, "white")
                if k == 1 and p.get(x, lip + 2)[3]:
                    p.px(x, lip + 2, "white")


#  An eye, as anime draws one, seven across and eleven down: a heavy lash over it that comes down its outer side, the iris dark under the lash and lighter
#  towards its foot, a round pupil, a big glint up and to the left and a small one low on the right, the white of the eye on its inner side, and
#  a faint line for the lower lid. K lash, d i l the iris from dark to light, p pupil, W glint, w white, s the lid.
EYE_L = ["KKKKKK.",
         "KdddddK",
         "KWWppdw",
         "KWWppiw",
         ".ipppiw",
         ".ipppiw",
         ".iippiw",
         ".iiiiiw",
         ".iiiWi.",
         ".lllll.",
         "..sss.."]
EYE_R = [row[::-1] for row in EYE_L]
EYE_C = {"K": "lash", "d": "iris_d", "i": "iris", "l": "iris_l", "p": "pupil", "W": "white", "w": "white", "s": "skin_d"}


def eye(p, x0, y0, outer, squint=0):
    """One open eye at (x0, y0), `outer` the side its lash flicks to (-1 left, 1 right); `squint` takes rows from under its lash (biting)."""
    rows = EYE_L if outer < 0 else EYE_R
    rows = [rows[0]] + rows[1 + squint:]
    for r, line in enumerate(rows):
        for c, ch in enumerate(line):
            if ch != ".":
                p.px(x0 + c, y0 + squint + r, EYE_C[ch])
    p.px(x0 - 1 if outer < 0 else x0 + 7, y0 + squint + 1, "lash")        # the flick at its corner


def features(p, hy, face, shark):
    """Her face: brows, eyes, a touch of blush, a small nose and mouth: as she is, happy, hurt, or biting."""
    lx, rx, ey = 14, 27, 20 + hy
    mx, my = 23, 33 + hy
    if face in ("plain", "bite"):
        sq = 2 if face == "bite" else 0
        eye(p, lx, ey, -1, sq)
        eye(p, rx, ey, 1, sq)
    if face in ("plain", "happy"):
        #  thin brows, seen through her fringe
        p.line([(lx + 1, ey - 3), (lx + 4, ey - 4)], "hair_dd")
        p.line([(rx + 1, ey - 4), (rx + 4, ey - 3)], "hair_dd")
    if face == "happy":
        #  eyes shut in two arches, a lash at each outer end
        for x0, s in ((lx + 1, -1), (rx, 1)):
            for dx, d in ((0, 3), (1, 2), (2, 1), (3, 1), (4, 2), (5, 3)):
                p.px(x0 + dx, ey + 2 + d, "lash")
            p.px(x0 + (0 if s < 0 else 5), ey + 6, "lash")
            p.px(x0 + (-1 if s < 0 else 6), ey + 4, "lash")
    if face == "hurt":
        #  eyes screwed shut: > and <, and a tear
        for x0, s in ((lx, 1), (rx + 6, -1)):
            for k in range(5):
                d = min(k, 4 - k)
                p.px(x0 + s * (d * 2), ey + 2 + k, "lash")
                p.px(x0 + s * (d * 2 + 1), ey + 2 + k, "lash")
        p.px(rx + 6, ey + 6, "tear")
        p.rect(rx + 6, ey + 7, rx + 7, ey + 8, "tear")
        p.px(rx + 6, ey + 7, "white")
    if face != "bite":
        #  blush: a round rosy patch under the outer corner of each eye
        for bx in (lx - 1, rx + 4):
            for x, y, c in [(x, y, "blush") for x in range(4) for y in (10, 11)] + [(x, y, "blush_l") for x in (1, 2) for y in (9, 12)]:
                if p.get(bx + x, ey + y) == rgb("skin"):
                    p.px(bx + x, ey + y, c)
        p.px(mx + 1, ey + 10, "skin_d")                            # her nose: a dot
    if face == "plain":
        #  a small smile (as a shark, with a fang)
        for dx, d in ((0, 0), (1, 1), (2, 1), (3, 0)):
            p.px(mx + dx, my + d - 1, "mouth")
        if shark:
            p.px(mx + 3, my + 1, "white")
            p.px(mx + 3, my + 2, "white")
    elif face == "happy":
        #  open, with her tongue and a small fang
        p.rect(mx - 1, my - 1, mx + 4, my - 1, "mouth")
        p.rect(mx, my, mx + 3, my + 1, "mouth_in")
        p.rect(mx + 1, my + 1, mx + 2, my + 1, "tongue")
        p.px(mx + 3, my, "white")
    elif face == "hurt":
        for dx in range(-1, 5):
            p.px(mx + dx, my + (dx % 2), "mouth")
    elif face == "bite":
        #  her brows down, and her mouth most of her face: a row of teeth above and one below
        p.line([(lx, ey), (lx + 5, ey + 2)], "lash", 2)
        p.line([(rx + 5, ey), (rx, ey + 2)], "lash", 2)
        x0, x1, y0, y1 = 13, 34, ey + 11, ey + 16
        p.rect(x0, y0, x1, y1, "lash")
        p.rect(x0 + 1, y0 + 1, x1 - 1, y1 - 1, "mouth_in")
        for x in range(x0 + 1, x1):
            k = (x - x0 - 1) % 4
            if k != 3:
                p.px(x, y0 + 1, "white")                          # the upper teeth: points down
            if k == 1:
                p.px(x, y0 + 2, "white")
            k = (x - x0 + 1) % 4
            if k != 3:
                p.px(x, y1 - 1, "white")                          # the lower ones, between them
            if k == 1:
                p.px(x, y1 - 2, "white")
        for x in (x0, x1):
            p.px(x, y0, "skin")
            p.px(x, y1, "skin")


# ── the poses: where the tail goes, how the hair sways, the legs, the arms, how far down she sits, how wide and how high the skirt ──
POSES = [
    dict(name="stand", dy=0, sway=0, skirt=0, lift=0,
         tail=[(18, 50), (10, 54), (4, 51), (2.5, 44), (2.5, 36), (4, 31)],
         legs=[([(20, 52), (20, 58), (20, 62)], 1), ([(27, 52), (27, 58), (27, 62)], 1)],
         arms=[[(16, 39), (14, 44), (14, 49)], [(31, 39), (33, 44), (33, 49)]]),
    dict(name="run_a", dy=1, sway=1, skirt=1, lift=0,
         tail=[(18, 52), (11, 55), (5, 54), (1, 50)],
         legs=[([(20, 53), (15, 57), (9, 59)], -1), ([(27, 53), (31, 58), (35, 62)], 1)],
         arms=[[(16, 40), (20, 45), (25, 46)], [(31, 40), (35, 43), (38, 47)]]),
    dict(name="run_b", dy=0, sway=0.6, skirt=0, lift=0,
         tail=[(18, 50), (10, 52), (4, 48), (2, 42), (3, 37)],
         legs=[([(25, 52), (29, 56), (25, 59)], -1), ([(23, 52), (23, 58), (23, 62)], 1)],
         arms=[[(16, 39), (12, 43), (10, 47)], [(31, 39), (33, 44), (30, 47)]]),
    dict(name="rise", dy=0, sway=-0.4, skirt=0, lift=0,
         tail=[(18, 51), (11, 55), (6, 60), (3, 64)],
         legs=[([(20, 52), (17, 56), (18, 60)], 1), ([(27, 52), (31, 55), (30, 59)], 1)],
         arms=[[(16, 39), (11, 37), (8, 33)], [(31, 39), (36, 37), (39, 33)]]),
    dict(name="fall", dy=0, sway=0, skirt=3, lift=1,
         tail=[(18, 49), (11, 49), (5, 45), (3, 39), (5, 34)],
         legs=[([(20, 52), (19, 57), (18, 62)], 1), ([(27, 52), (28, 57), (30, 62)], 1)],
         arms=[[(16, 39), (10, 40), (6, 39)], [(31, 39), (37, 40), (41, 39)]]),
]
#  the rows of the sheet: the face, and whether she is a shark
ROWS = [("plain", False), ("happy", False), ("hurt", False), ("plain", True), ("bite", True)]


#  She is a chibi: a big head on a small body. The parts are drawn with the numbers of a taller girl, and put in the picture so: her body,
#  legs, arms and tail squeezed towards her feet (BODY of their height, a little narrower), her head brought down onto its shoulders, her
#  hair behind kept to her shoulders. The rows left empty over her ears (TOP) are made up for by the game, which draws the picture that much
#  bigger from her feet: so it is her head that grows.
BODY = 0.66
NECK = 37
TOP = round((CH - NECK) * (1 - BODY))


def picture(pose, face="plain", shark=False):
    p = Pic(SWING_PAD if "tilt" in pose else PAD)
    dy = pose["dy"]
    #  (a swing's poses lean: everything above her feet is pushed across, more the higher it is, her head with her shoulders; and `turn`
    #  narrows her body, turned part of the way round)
    lean, turn = pose.get("lean", 0), pose.get("turn", 1)
    small = lambda x, y: (23.5 + (x - 23.5) * 0.86 * turn + lean * (62 - y) / 23, CH - (CH - y) * BODY)
    legs = lambda x, y: (23.5 + (x - 23.5) * 0.86, CH - (CH - y) * BODY)
    p.tf = legs
    if WHO == "oni" and not shark:
        scabbard(p, pose["name"], dy)
    else:
        tail(p, [(x, y + dy) for x, y in pose["tail"]], shark)
    p.tf = lambda x, y: (x + lean * 1.15, y + TOP if y < 20 else 20 + TOP + (y - 20) * 0.72)
    back_hair(p, dy, pose["sway"])
    p.tf = legs
    for pts, toe in pose["legs"]:
        leg(p, pts, toe, shark)
    #  the far arm behind her body, the near one in front of it
    p.tf = small
    body(p, dy, pose["skirt"], pose["lift"])
    for pts in pose["arms"]:
        arm(p, [(x, y + dy) for x, y in pts])
    p.tf = lambda x, y: (x + lean * 1.15, y + TOP)
    head(p, dy, face, shark)
    return p.outlined(pose.get("tilt", 0), "tilt" in pose)


#  Swinging the dragon's bone, like a bat: three pictures, facing right (the game turns them round). She winds up, leaning back on her back
#  foot, her front foot off the ground, both paws on the bone up behind her shoulder; she swings through, stepping out and throwing her
#  shoulders round after it, both arms out in front, her skirt and tail flung out by the turn; and she follows through, up on the toe of her
#  back foot, her paws carried on up past her front shoulder and the bone up with them. All of her tips with it: back, then
#  far forward, then upright again. `hands`: where her paws are (the bone's grip goes there), and `bone`: which
#  way it points (degrees, 0 straight up, clockwise).
#  (their pictures are wider than her others by SWING_PAD each side: she leans out of her own)
SWING_PAD = 18
SWING = [
    dict(name="wind", dy=2, sway=-1.5, skirt=1, lift=0, lean=-1.5, turn=0.9, tilt=-13, hands=(9, 35), bone=-58,
         tail=[(18, 53), (12, 57), (7, 60), (2, 58)],
         legs=[([(20, 54), (16, 58), (17, 62)], 1), ([(27, 54), (33, 56), (32, 59)], 1)],
         arms=[[(17, 41), (11, 40), (9, 35)], [(31, 41), (20, 42), (10, 36)]]),
    dict(name="hit", dy=2, sway=3, skirt=4, lift=1, lean=2.0, turn=0.78, tilt=17, hands=(42, 38), bone=86,
         tail=[(18, 51), (10, 49), (4, 44), (3, 37)],
         legs=[([(20, 54), (13, 58), (8, 62)], 1), ([(27, 54), (34, 57), (37, 62)], 1)],
         arms=[[(18, 41), (29, 42), (41, 39)], [(30, 41), (37, 40), (42, 38)]]),
    dict(name="through", dy=0, sway=-2, skirt=2.5, lift=0, lean=1.0, turn=0.86, tilt=7, hands=(39, 32), bone=30,
         tail=[(18, 50), (11, 54), (6, 53), (3, 48), (4, 43)],
         legs=[([(20, 52), (24, 57), (20, 61)], 1), ([(27, 52), (30, 57), (32, 62)], 1)],
         arms=[[(18, 39), (29, 37), (38, 33)], [(30, 39), (38, 38), (39, 32)]]),
]


def swing_hand(pose):
    """Where her paws are in a swing's picture, from the middle of its bottom edge (across, and up)."""
    x, y = pose["hands"]
    y += pose["dy"]
    px = 23.5 + (x - 23.5) * 0.86 * pose["turn"] + pose["lean"] * (62 - y) / 23
    py = CH - (CH - y) * BODY
    #  (tipped over with the rest of her, about her feet)
    a = math.radians(pose["tilt"])
    dx, dy = px - 23.5, py - (CH - 3)
    px, py = 23.5 + dx * math.cos(a) - dy * math.sin(a), CH - 3 + dx * math.sin(a) + dy * math.cos(a)
    return (round(px + SHIFT - 23.5), round(CH - py))


#  The shark's bite: a shark's head that comes out ahead of her, opens wide and snaps shut. Six pictures, BW x BH pixels each, facing right (the
#  game turns them round), two across, under her own rows of the sheet. Each is drawn whole on the grid, pixel by pixel as she is: nothing in the
#  game turns or bends them. Its jaws meet at HINGE.
BW, BH = 96, 66
HINGE = (20, 36)
BITE = [0, 13, 27, 40, 18, -1]        # how wide its jaws are in each (degrees; -1: shut on something, with the sparks of it)
BITE_OUTLINE = "#1f3048"


def bite(gape):
    im = Image.new("RGBA", (BW, BH), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    snap = gape < 0
    gape = max(gape, 0)
    up, lo = -0.42 * gape, 0.58 * gape

    def at(pts, deg):
        c, s_ = math.cos(math.radians(deg)), math.sin(math.radians(deg))
        return [(HINGE[0] + x * c - y * s_, HINGE[1] + x * s_ + y * c) for x, y in pts]

    def poly(pts, deg, c):
        d.polygon(at(pts, deg), fill=rgb(c))

    def line(pts, deg, c, w=1):
        d.line(at(pts, deg), fill=rgb(c), width=w)

    def dot(x, y, deg, c, r=0):
        (x, y), = at([(x, y)], deg)
        x, y = round(x), round(y)
        d.rectangle([x - r, y - r, x + r, y + r], fill=rgb(c))

    #  down its throat: dark between the jaws, and a tongue on the lower one
    if gape > 0:
        d.polygon(at([(-4, -2), (30, 0), (56, 1)], up) + at([(52, 3), (30, 4), (-4, 4)], lo), fill=rgb("mouth_in"))
        d.polygon(at([(-6, -8), (14, 0)], up) + at([(14, 4), (-6, 10)], lo), fill=rgb("#5c1028"))
        poly([(6, 3), (20, -1 - gape * 0.06), (38, 0), (44, 3)], lo, "tongue")
        line([(12, 2), (36, 1)], lo, "mouth")
    #  its lower jaw: pale, darker under its chin, a rim of gum, and teeth standing up
    poly([(-8, 2), (52, 3), (55, 6), (50, 10), (36, 14), (12, 15), (-6, 10)], lo, "belly")
    poly([(-6, 10), (12, 15), (36, 14), (50, 10), (40, 11), (12, 12)], lo, "shark_l")
    line([(0, 3), (52, 4)], lo, "mouth")
    for n in range(7):
        x = 6 + n * 6.5
        poly([(x, 3), (x + 4, 3), (x + 2, -2 if n % 2 == 0 else -1)], lo, "white")
    #  its head: a fin on its back, the snout, a darker back and a pale underside, gum and teeth, gills, a nostril, and an eye that means it
    poly([(-6, -20), (-16, -38), (-9, -39), (12, -24)], up, "shark_d")
    line([(-14, -36), (4, -24)], up, "shark_dd")
    poly([(-10, 1), (-12, -18), (0, -25), (16, -27), (34, -23), (50, -14), (60, -5), (61, -1), (57, 1)], up, "shark")
    poly([(-12, -18), (0, -25), (16, -27), (34, -23), (50, -14), (60, -5), (48, -10), (32, -18), (14, -21), (-2, -19), (-11, -12)], up, "shark_d")
    line([(2, -24), (16, -26), (32, -22)], up, "shark_l")
    poly([(4, 1), (57, 1), (61, -1), (58, -4), (40, -5), (20, -4)], up, "belly")
    line([(0, 0), (56, 0)], up, "mouth")
    for n in range(8):
        x = 4 + n * 6.5
        poly([(x, 1), (x + 4, 1), (x + 2, 6 if n % 2 == 0 else 5)], up, "white")
    for n in range(3):
        line([(-2 - n * 4, -15), (-4 - n * 4, -6)], up, "shark_dd")
    dot(55, -5, up, "shark_dd")
    #  the eye: white, a dark pupil looking where it bites, a glint, and a heavy brow
    for (x, y) in [(31, -15), (32, -15), (33, -15), (30, -14), (31, -14), (32, -14), (33, -14), (34, -14), (30, -13), (31, -13), (32, -13), (33, -13), (34, -13), (31, -12), (32, -12), (33, -12)]:
        dot(x, y, up, "white")
    for (x, y) in [(32, -14), (33, -14), (32, -13), (33, -13)]:
        dot(x, y, up, "pupil")
    dot(33, -14, up, "white")
    line([(27, -18), (36, -15)], up, "pupil", 2)
    #  a dark outline round it all
    out = im.copy()
    o = rgb(BITE_OUTLINE)
    for y in range(BH):
        for x in range(BW):
            if im.getpixel((x, y))[3] == 0 and any(im.getpixel((x + dx, y + dy))[3] for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)) if 0 <= x + dx < BW and 0 <= y + dy < BH):
                out.putpixel((x, y), o)
    #  shut on something: sparks fly from between its teeth
    if snap:
        do = ImageDraw.Draw(out)
        hx, hy = HINGE[0] + 60, HINGE[1] + 1
        for a, r0, r1, c in [(-62, 5, 12, "white"), (-34, 6, 15, "bell"), (-8, 7, 14, "white"), (20, 6, 15, "bell"), (48, 5, 12, "white"), (-48, 14, 17, "bell"), (6, 16, 19, "white"), (34, 15, 18, "white")]:
            ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))
            do.line([(hx + r0 * ca * 0.8, hy + r0 * sa), (hx + r1 * ca * 0.8, hy + r1 * sa)], fill=rgb(c), width=1)
    return out


#  A fish to eat, its nose to the left: FW x FH pixels, four pictures of it across (its tail up, its tail down, then turning away: three
#  quarters on, and edge on), and a row for each kind (the plain one, the golden one). The game shows them one after another, and turned
#  round for the other half of a turn: it spins as a coin does.
FW, FH = 34, 22
FISH = [("#ffb86b", "#e8923f", "#ffe0b0", "#8a4a1c"), ("#ffd84a", "#e8ae1c", "#fff3b8", "#8a5a00")]   # its colour, darker, its belly, its outline
FISH_POSES = [(1.0, -1), (1.0, 1), (0.62, 0), (0.16, 0)]                                              # how wide it is seen, and where its tail is


def fish(col, dark, belly, line, wide, wag):
    im = Image.new("RGBA", (FW, FH), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    mid = (FW - 1) / 2
    X = lambda x: mid + (x - mid) * wide
    P = lambda pts: [(X(x), y) for x, y in pts]
    if wide > 0.3:
        #  its tail (forked, a ray along each half), the fin on its back, and its body with a paler belly
        d.polygon(P([(23, 11), (32, 4 + wag), (29, 11 + wag * 0.5), (32, 18 + wag)]), fill=rgb(dark))
        d.line(P([(25, 10), (31, 5 + wag)]), fill=rgb(col))
        d.line(P([(25, 12), (31, 17 + wag)]), fill=rgb(col))
        d.polygon(P([(9, 5), (15, 1), (20, 6)]), fill=rgb(dark))
    else:
        d.polygon([(mid - 1, 1), (mid + 1, 1), (mid + 1, 5), (mid - 1, 5)], fill=rgb(dark))
    d.ellipse([X(1), 3, X(25), 18], fill=rgb(col))
    body = im.copy()
    d.ellipse([X(3), 11, X(23), 20], fill=rgb(belly))
    #  (the belly only where the body is)
    for y in range(FH):
        for x in range(FW):
            if body.getpixel((x, y))[3] == 0 or body.getpixel((x, y)) == rgb(dark):
                im.putpixel((x, y), body.getpixel((x, y)))
    if wide > 0.3:
        #  scales, a gill, the fin at its side, its mouth and its eye
        for sx, sy in [(12, 8), (16, 7), (20, 9), (14, 11), (18, 12), (22, 11)]:
            d.point(P([(sx, sy)]) + P([(sx + 1, sy + 1)]), fill=rgb(dark))
        d.line(P([(8, 7), (9, 10), (8, 13)]), fill=rgb(dark))
        d.polygon(P([(11, 12), (16, 14), (12, 16)]), fill=rgb(dark))
        d.point(P([(1, 12)]) + P([(2, 12)]), fill=rgb(line))
        ex = round(X(5))
        d.rectangle([ex - 1, 8, ex, 9], fill=rgb("pupil"))
        if wide > 0.9:
            d.point([(ex - 1, 8)], fill=rgb("white"))
    else:
        d.point([(mid - 2, 9), (mid + 2, 9)], fill=rgb("pupil"))
    out = im.copy()
    for y in range(FH):
        for x in range(FW):
            if im.getpixel((x, y))[3] == 0 and any(im.getpixel((x + dx, y + dy))[3] for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)) if 0 <= x + dx < FW and 0 <= y + dy < FH):
                out.putpixel((x, y), rgb(line))
    return out


def flame(gold, step):
    """What Akane gathers where Peek eats fish: a spirit's flame, the size of a fish's picture, flickering (four pictures: its tip leans one
    way, stands, leans the other, stands). Red, its heart pale; the rare one (Peek's golden fish) blue and white. Two small eyes in it."""
    im = Image.new("RGBA", (FW, FH), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    out_c, mid_c, core_c, line = ("#4aa8ff", "#a6dcff", "#ffffff", "#123a6e") if gold else ("#ff3b4a", "#ff8a5a", "#fff0c0", "#5a0f1c")
    lean = (-2.5, 0, 2.5, 0)[step]
    tall = (0, 1, 0, -1)[step]
    cx = 16.5
    d.ellipse([cx - 6.5, 8, cx + 6.5, 20], fill=rgb(out_c))
    d.polygon([(cx - 5.5, 12), (cx + lean, 1 - tall), (cx + 5.5, 12)], fill=rgb(out_c))
    d.ellipse([cx - 4, 11, cx + 4, 19.5], fill=rgb(mid_c))
    d.polygon([(cx - 3, 13), (cx + lean * 0.6, 6 - tall), (cx + 3, 13)], fill=rgb(mid_c))
    d.ellipse([cx - 2, 14.5, cx + 2, 19], fill=rgb(core_c))
    d.point([(cx - 2.5, 13), (cx + 2.5, 13)], fill=rgb(line))
    #  (a spark thrown off it)
    d.point([(cx + (7 if step % 2 else -8), 5 + step)], fill=rgb(mid_c))
    return edged(im, line)


#  The critters, facing right (the game turns them round), a row for each land they are dressed for (the meadow, the ice, the desert, the lava
#  cave, the neon city, the wasteland, where they are their own bones) and three pictures across: two of it going, and one of it flat (landed on).
LANDS = 6
BUN = (44, 46)
VAC = (50, 24)
CUC = (36, 88)
BUN_C = [("#9aa3b5", "#6c727f"), ("#eef4fb", "#b9cbe0"), ("#c9a877", "#9a7a50"), ("#3b2c2c", "#241a1a"), ("#3a2466", "#24143f"), ("#e9dfc6", "#a8997c")]
VAC_C = [("#39424f", "#22282f"), ("#9fc4e0", "#6f97b8"), ("#c9a877", "#9a7a50"), ("#3b2c2c", "#241a1a"), ("#39424f", "#22282f"), ("#e3d8bd", "#a8997c")]
CUC_C = [("#58b368", "#397444"), ("#a8d8f0", "#78b0d0"), ("#5f9a4a", "#3f7032"), ("#3b2c2c", "#241a1a"), ("#2a1a55", "#1a0f38"), ("#e9dfc6", "#a8997c")]
LIT = ["#ffffff", "#ffffff", "#e9cf9a", "#ff7a2a", "#35e8ff", "#ffffff"]          # what is laid on one: snow, sand, fire, neon
PETAL = ["#ffd84a", "#ffffff", "#ff7ab0", "#ff7a2a", "#ff2bd6", "#8a7a66"]
INK = "#1a1a1a"
SOCKET = "#2a1e18"


def shade(c, k):
    """A colour towards black (k below 0) or white."""
    r, g, b, _ = rgb(c)
    t = 255 if k > 0 else 0
    k = abs(k)
    return "#%02x%02x%02x" % (round(r + (t - r) * k), round(g + (t - g) * k), round(b + (t - b) * k))


def edged(im, line):
    """The picture with a dark line round what was drawn."""
    out = im.copy()
    w, h = im.size
    for y in range(h):
        for x in range(w):
            if im.getpixel((x, y))[3] == 0 and any(im.getpixel((x + dx, y + dy))[3] for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)) if 0 <= x + dx < w and 0 <= y + dy < h):
                out.putpixel((x, y), rgb(line))
    return out


def flat(im, wide=1.3, tall=0.3):
    """Landed on: the same picture, pressed down onto its feet."""
    w, h = im.size
    box = im.getbbox()
    cut = im.crop(box)
    nw, nh = min(round(cut.width * wide), w), max(round(cut.height * tall), 3)
    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    out.paste(cut.resize((nw, nh), Image.NEAREST), ((w - nw) // 2, box[3] - nh))
    return out


def bunny(land, step):
    """A dust bunny: a ball of fluff with two floppy ears, loose hairs, a scowl with two teeth, and quick feet."""
    w, h = BUN
    im = Image.new("RGBA", BUN, (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    bc, bd = BUN_C[land]
    bones = land == 5
    s = 1 if step else -1
    cx, cy = 21, 28 - step
    for fx in (cx - 7 + 2 * s, cx + 7 - 2 * s):
        d.ellipse([fx - 5, 41, fx + 5, 45], fill=rgb(INK))
    #  its ears, flopping as it goes
    for side in (-1, 1):
        bx, tip = cx + side * 8, (cx + side * (11 + s), 4 + (1 - step))
        d.line([(bx, cy - 11), (bx + side * 2, cy - 18), tip], fill=rgb(bd), width=7)
        d.ellipse([tip[0] - 3, tip[1] - 3, tip[0] + 3, tip[1] + 3], fill=rgb(bd))
        d.line([(bx, cy - 11), (bx + side * 2, cy - 18), tip], fill=rgb(bc), width=4)
        if not bones:
            d.line([(bx + side, cy - 13), (bx + side * 2, cy - 18), (tip[0], tip[1] + 2)], fill=rgb("#ff9bb3"), width=1)
    #  loose hairs, then the fluff: a darker ring of tufts behind a lighter one
    for n in range(6):
        a = math.radians(n * 60 + 20 + 8 * s)
        d.line([(cx + 13 * math.cos(a), cy + 13 * math.sin(a)), (cx + 20 * math.cos(a + 0.15), cy + 20 * math.sin(a + 0.15))], fill=rgb(bd))
    for n in range(11):
        a = math.radians(n * 32.7)
        x, y = cx + 14 * math.cos(a), cy + 13.5 * math.sin(a)
        d.ellipse([x - 5, y - 5, x + 5, y + 5], fill=rgb(bd))
    for n in range(9):
        a = math.radians(n * 40 + 15)
        x, y = cx + 11.5 * math.cos(a), cy + 11 * math.sin(a)
        d.ellipse([x - 5.5, y - 5.5, x + 5.5, y + 5.5], fill=rgb(bc))
    d.ellipse([cx - 13, cy - 13, cx + 13, cy + 13], fill=rgb(bc))
    d.ellipse([cx - 10, cy - 11, cx - 1, cy - 6], fill=rgb(shade(bc, 0.3)))
    for n in range(5):
        x, y = cx - 8 + n * 4, cy + 6 + (n * 7) % 5
        d.line([(x - 1, y), (x, y + 1), (x + 1, y)], fill=rgb(bd))
    #  its face, a little towards where it is going
    fx = cx + 2
    for side in (-1, 1):
        ex = fx + side * 6
        if bones:
            d.ellipse([ex - 4, cy - 6, ex + 4, cy + 4], fill=rgb(SOCKET))
            d.point([(ex + 1, cy - 1)], fill=rgb("#ff5a3a"))
        else:
            d.ellipse([ex - 4, cy - 6, ex + 3, cy + 3], fill=rgb(INK))
            d.ellipse([ex - 3, cy - 5, ex + 2, cy + 2], fill=rgb("white"))
            d.rectangle([ex, cy - 2, ex + 1, cy], fill=rgb(INK))
            d.point([(ex + 1, cy - 2)], fill=rgb("white"))
            d.line([(ex + side * 5, cy - 9), (ex - side * 3, cy - 5)], fill=rgb(INK), width=2)
            d.rectangle([ex + side * 4 - 1, cy + 4, ex + side * 4 + 1, cy + 5], fill=rgb("#ff8fc0"))
    if bones:
        d.polygon([(fx, cy + 2), (fx + 1, cy + 5), (fx - 1, cy + 5)], fill=rgb(SOCKET))
        d.rectangle([fx - 6, cy + 7, fx + 6, cy + 10], fill=rgb("#f6efdc"))
        for n in range(5):
            d.line([(fx - 4 + n * 2, cy + 7), (fx - 4 + n * 2, cy + 10)], fill=rgb(SOCKET))
        d.line([(cx - 4, cy - 13), (cx - 2, cy - 10), (cx - 4, cy - 8)], fill=rgb("#7a6a54"))
    else:
        d.line([(fx - 4, cy + 8), (fx - 2, cy + 6), (fx + 2, cy + 6), (fx + 4, cy + 8)], fill=rgb(INK))
        d.rectangle([fx - 2, cy + 7, fx - 1, cy + 8], fill=rgb("white"))
        d.rectangle([fx + 1, cy + 7, fx + 2, cy + 8], fill=rgb("white"))
    #  snow on its head (the ice); a crack with fire in it (the cave); a ring of neon round it (the city)
    if land == 1:
        d.ellipse([cx - 10, cy - 16, cx + 10, cy - 10], fill=rgb("white"))
    if land == 3:
        d.line([(cx - 8, cy - 3), (cx - 10, cy + 1), (cx - 7, cy + 5), (cx - 9, cy + 10)], fill=rgb(LIT[3]))
    out = edged(im, shade(bd, -0.5))
    if land == 4:
        ImageDraw.Draw(out).ellipse([cx - 18, cy - 17, cx + 18, cy + 17], outline=rgb(LIT[4]))
    return out


def vacuum(land, step):
    """A robot vacuum: a low puck with a bumper, a dark visor with two red eyes that scowl, a turret that scans, a brush out in front, and wheels."""
    w, h = VAC
    im = Image.new("RGBA", VAC, (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    vc, vd = VAC_C[land]
    #  the brush, spinning ahead of it
    for (x1, y1) in ([(49, 17), (47, 22), (44, 18)] if step else [(48, 20), (45, 16), (49, 22)]):
        d.line([(45, 20), (x1, y1)], fill=rgb("#ffd84a"))
    for wx in (14, 34):
        d.ellipse([wx - 4, 15, wx + 4, 23], fill=rgb(INK))
        d.rectangle([wx - 1, 18, wx + 1, 20], fill=rgb("#8a8f9c"))
        d.point([(wx + (3 if step else 0), 19 + (0 if step else 3))], fill=rgb("#8a8f9c"))
    #  the turret on its lid, and its light
    d.rounded_rectangle([14, 1, 26, 6], 2, fill=rgb(vd))
    lx = 17 + 5 * step
    d.rectangle([lx, 2, lx + 2, 3], fill=rgb("#7ee7ff"))
    #  the body: its lid, a lighter band, the bumper round its foot
    d.rounded_rectangle([3, 5, 44, 20], 7, fill=rgb(vc))
    d.line([(9, 7), (38, 7)], fill=rgb(shade(vc, 0.28)), width=2)
    d.rounded_rectangle([3, 14, 44, 20], 3, fill=rgb(vd))
    d.line([(5, 14), (42, 14)], fill=rgb(shade(vd, 0.2)))
    if land in (1, 2):
        d.ellipse([8, 3, 34, 8], fill=rgb(LIT[land]))
    if land == 3:
        d.line([(5, 17), (42, 17)], fill=rgb(LIT[3]))
    if land == 5:
        for n in range(5):
            d.line([(8 + n * 4, 7), (9 + n * 4, 13)], fill=rgb("#7a6a54"))
    #  the lights at its back: one green, one amber that blinks
    d.rectangle([7, 10, 8, 11], fill=rgb("#63e6a0"))
    d.rectangle([11, 10, 12, 11], fill=rgb("#ffb86b" if step else shade("#ffb86b", -0.6)))
    #  the visor, and the eyes in it: the side of each next to the other is the low one (a scowl)
    d.rounded_rectangle([22, 8, 43, 14], 3, fill=rgb("#10131a"))
    d.line([(24, 9), (41, 9)], fill=rgb("#2a2f3a"))
    for ex, inner in ((27, 1), (35, -1)):
        d.rectangle([ex, 11, ex + 4, 13], fill=rgb("#ff4d5e"))
        d.rectangle([ex + (0 if inner < 0 else 3), 10, ex + (1 if inner < 0 else 4), 10], fill=rgb("#ff4d5e"))
    return edged(im, shade(vd, -0.5))


def cucumber(land, step):
    """A cucumber, tall: warts down its sides, pale stripes, a flower on its head, a scowl with one fang. `step` 1: long, on its way up or down."""
    w, h = CUC
    im = Image.new("RGBA", CUC, (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    cc, cd_ = CUC_C[land]
    bones = land == 5
    top = 24 - 8 * step            # the top of its body
    foot = 86
    cx = 18
    for fx in (cx - 7, cx + 7):
        d.ellipse([fx - 5, foot - 3, fx + 5, foot + 1], fill=rgb(cd_))
    n_w = 8
    for n in range(n_w):
        wy = foot - 10 - n * (foot - top - 22) / (n_w - 1)
        wx = cx + (1 if n % 2 else -1) * 14
        d.ellipse([wx - 2, wy - 2, wx + 2, wy + 2], fill=rgb(cc))
        if land == 2:
            d.line([(wx, wy), (wx + (5 if n % 2 else -5), wy - 2)], fill=rgb("#f6efdc"))
    #  the stalk and its flower
    d.rectangle([cx - 2, top - 7, cx + 1, top + 2], fill=rgb(cd_))
    for n in range(5):
        a = math.radians(n * 72 + 18)
        x, y = cx + 1 + 4 * math.cos(a), top - 10 + 4 * math.sin(a)
        d.ellipse([x - 3, y - 3, x + 3, y + 3], fill=rgb(PETAL[land]))
    d.ellipse([cx - 1, top - 12, cx + 3, top - 8], fill=rgb("#f08a2e"))
    #  the body: darker down one side, pale stripes along it, and darker bumps
    d.rounded_rectangle([cx - 14, top, cx + 13, foot - 2], 13, fill=rgb(cc))
    d.rounded_rectangle([cx + 4, top + 5, cx + 12, foot - 6], 5, fill=rgb(shade(cc, -0.13)))
    d.line([(cx - 9, top + 9), (cx - 9, foot - 10)], fill=rgb(shade(cc, 0.3) if land != 4 else "#7dff5a"), width=2)
    d.line([(cx - 2, top + 5), (cx - 2, foot - 6)], fill=rgb(shade(cc, 0.16)))
    d.line([(cx + 5, top + 7), (cx + 5, foot - 8)], fill=rgb(shade(cc, 0.1)))
    for n in range(9):
        bx = cx - 9 + (n * 7) % 19
        by = foot - 8 - (n * 11) % 22 if n < 6 else top + 5 + (n * 5) % 9
        d.rectangle([bx, by, bx + 1, by + 1], fill=rgb(cd_))
    fy = top + 22                  # its eyes
    if land == 3:
        d.line([(cx - 8, foot - 8), (cx - 5, foot - 13), (cx - 9, foot - 18), (cx - 6, foot - 24)], fill=rgb(LIT[3]))
    if bones:
        for n in range(6):
            yy = foot - 8 - n * 6 if n < 3 else top + 4 + (n - 3) * 4
            d.line([(cx - 12, yy), (cx + 11, yy)], fill=rgb("#7a6a54"))
    d.rectangle([cx - 9, top + 5, cx - 6, top + 7], fill=rgb(shade(cc, 0.4)))
    #  the face: wide eyes under heavy brows, dark cheeks, and a scowl with a fang
    for side in (-1, 1):
        ex = cx + side * 6
        d.ellipse([ex - 5, fy - 5, ex + 4, fy + 5], fill=rgb(INK))
        d.ellipse([ex - 4, fy - 4, ex + 3, fy + 4], fill=rgb("white"))
        d.rectangle([ex - 1, fy - 1, ex + 2, fy + 2], fill=rgb(INK))
        d.point([(ex + 2, fy - 1)], fill=rgb("white"))
        d.line([(ex + side * 6, fy - 9), (ex - side * 4, fy - 4)], fill=rgb(INK), width=2)
        d.ellipse([cx + side * 10 - 3, fy + 5, cx + side * 10 + 2, fy + 8], fill=rgb(cd_))
    d.line([(cx - 5, fy + 12), (cx - 2, fy + 9), (cx + 2, fy + 9), (cx + 5, fy + 12)], fill=rgb(INK), width=2)
    d.polygon([(cx + 1, fy + 10), (cx + 3, fy + 10), (cx + 2, fy + 13)], fill=rgb("white"))
    return edged(im, shade(cd_, -0.5))


#  The newer critters, as the others are: a row for each land, two pictures of it going and one of it flat.
BAT = (40, 30)
VULTURE = (60, 42)
LLAMA = (74, 88)
BURR = (38, 38)
BAT_C = [("#6b5a8e", "#473a66"), ("#dfeaf6", "#a9bfd8"), ("#b98f5e", "#8a673e"), ("#4a2f2f", "#2a1818"), ("#2c1f5c", "#1a1038"), ("#e9dfc6", "#a8997c")]
WING_C = ["#8a6fb0", "#bcd3ea", "#d8a86a", "#ff7a2a", "#ff2bd6", "#cfc4a8"]
LLAMA_C = [("#f3e6cc", "#cdb48c"), ("#ffffff", "#bcd3ea"), ("#c9935a", "#96683a"), ("#4a3434", "#2a1c1c"), ("#4a2f8a", "#2a1a55"), ("#e9dfc6", "#a8997c")]   # its wool, and its shadow
WET = ["#5ab8f0", "#9fe0ff", "#f0c060", "#ff7a2a", "#35e8ff", "#a6d63a"]   # what it spits, land by land (the game colours its drops the same)
BURR_C = [("#7a9a3a", "#4f6a22", "#c9e07a"), ("#bfe0f5", "#7fb0d4", "#ffffff"), ("#b88a4a", "#7a5a2c", "#e9cf9a"), ("#4a3030", "#2a1818", "#ff7a2a"), ("#3a2466", "#1f123f", "#35e8ff"), ("#e9dfc6", "#a8997c", "#ffffff")]


def bat(land, step):
    """A bat: a round furred body, two big ears, wings up (0) or down (1), a scowl with two fangs. In the wasteland it is its own bones."""
    im = Image.new("RGBA", BAT, (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    bc, bd = BAT_C[land]
    wc = WING_C[land]
    bones = land == 5
    cx, cy = 20, 15 + step
    for side in (-1, 1):
        sh = cx + side * 6
        if step == 0:
            tip, el, lo = (cx + side * 19, 2), (cx + side * 13, 5), (cx + side * 17, 15)
        else:
            tip, el, lo = (cx + side * 18, 25), (cx + side * 14, 14), (cx + side * 11, 24)
        #  the skin of the wing, scalloped along its edge, and the bones of it over that
        mid = ((tip[0] + lo[0]) / 2 - side * 2, (tip[1] + lo[1]) / 2 - (3 if step == 0 else -1))
        if not bones:
            d.polygon([(sh, cy - 3), el, tip, mid, lo, (sh, cy + 5)], fill=rgb(wc))
            d.polygon([(sh, cy + 1), mid, lo, (sh, cy + 5)], fill=rgb(shade(wc, -0.25)))
        d.line([(sh, cy - 3), el, tip], fill=rgb(bd), width=2)
        d.line([el, lo], fill=rgb(bd))
        d.line([el, mid], fill=rgb(bd))
        #  an ear
        d.polygon([(cx + side * 3, cy - 6), (cx + side * 8, cy - 14), (cx + side * 9, cy - 4)], fill=rgb(bd))
        if not bones:
            d.polygon([(cx + side * 5, cy - 7), (cx + side * 7, cy - 11), (cx + side * 8, cy - 6)], fill=rgb("#ff9bb3"))
    d.ellipse([cx - 8, cy - 8, cx + 8, cy + 8], fill=rgb(bc))
    d.ellipse([cx - 6, cy - 7, cx, cy - 3], fill=rgb(shade(bc, 0.3)))
    d.chord([cx - 8, cy - 8, cx + 8, cy + 8], 20, 160, fill=rgb(shade(bc, -0.15)))
    for side in (-1, 1):
        ex = cx + side * 4
        if bones:
            d.ellipse([ex - 2, cy - 3, ex + 2, cy + 2], fill=rgb(SOCKET))
            d.point([(ex, cy)], fill=rgb("#ff5a3a"))
        else:
            d.rectangle([ex - 2, cy - 2, ex + 1, cy + 1], fill=rgb("white"))
            d.rectangle([ex - (1 if side > 0 else 0), cy - 1, ex + (0 if side > 0 else 1), cy + 1], fill=rgb("#ff4d5e" if land in (3, 4) else INK))
            d.line([(ex + side * 3, cy - 5), (ex - side * 2, cy - 3)], fill=rgb(INK))
        #  a foot
        d.line([(cx + side * 3, cy + 8), (cx + side * 3, cy + 10)], fill=rgb(bd))
    d.line([(cx - 3, cy + 4), (cx + 3, cy + 4)], fill=rgb(SOCKET if bones else INK))
    d.point([(cx - 2, cy + 5), (cx + 2, cy + 5)], fill=rgb("white"))
    if land == 1:
        d.line([(cx - 4, cy - 8), (cx + 4, cy - 8)], fill=rgb("white"))
    out = edged(im, shade(bd, -0.55))
    if land == 4:
        ImageDraw.Draw(out).point([(cx - 19, 2 if step == 0 else 25), (cx + 19, 2 if step == 0 else 25)], fill=rgb(LIT[4]))
    return out


def vulture(land, step):
    """The desert's bat, and the wasteland's: a vulture, seen from in front. Broad dark wings with long feathers at their ends like fingers, up (0)
    or down (1), a hunched body, a ruff of white down, a bald pink head on a bare neck with a scowl and a hooked beak, and claws. In the
    wasteland it is its own bones, a few feathers still on its wings."""
    im = Image.new("RGBA", VULTURE, (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    bones = land == 5
    bc, bd = ("#e9dfc6", "#a8997c") if bones else ("#5a4636", "#33261c")
    fc = "#6f6552" if bones else "#7a6048"
    cx, cy = 30, 21 + step
    for side in (-1, 1):
        sh = cx + side * 7
        if step == 0:
            el, tip = (cx + side * 17, cy - 12), (cx + side * 26, cy - 17)
            ends = [(cx + side * 27, cy - 12 + i * 4) for i in range(4)]
        else:
            el, tip = (cx + side * 17, cy - 1), (cx + side * 25, cy + 9)
            ends = [(cx + side * (26 - i * 3), cy + 13 + (i % 2)) for i in range(4)]
        if bones:
            #  the bones of its wing, and what feathers are left on it
            for i, e in enumerate(ends):
                if i % 2 == 0:
                    d.line([el, e], fill=rgb(fc), width=2)
            d.line([(sh, cy - 3), el, tip], fill=rgb(bc), width=2)
            d.ellipse([el[0] - 2, el[1] - 2, el[0] + 2, el[1] + 2], fill=rgb(bc))
            for e in ends[1:]:
                d.line([el, e], fill=rgb(bd))
        else:
            #  the wing: its arm along the top, a lighter band of small feathers under that, long dark feathers, and its fingers
            d.polygon([(sh, cy - 5), el, tip] + ends + [(sh, cy + 7)], fill=rgb(bd))
            d.polygon([(sh, cy - 5), el, tip, ((el[0] + ends[1][0]) / 2, (el[1] + ends[1][1]) / 2), (sh, cy + 1)], fill=rgb(bc))
            d.line([(sh, cy - 5), el, tip], fill=rgb(fc), width=2)
            for i, e in enumerate(ends):
                d.line([el, e], fill=rgb(shade(bd, -0.35)))
                d.line([(e[0] - side, e[1]), (e[0] - side * 3, e[1] - (1 if step == 0 else 2))], fill=rgb(fc))
            for i in range(3):
                x = sh + side * (3 + i * 3)
                d.point([(x, cy + (1 if step == 0 else 3) - i * (2 if step == 0 else 0))], fill=rgb(fc))
    if bones:
        #  its ribs, its breastbone, its claws
        d.line([(cx, cy - 4), (cx, cy + 8)], fill=rgb(bc), width=2)
        for i in range(4):
            y = cy - 3 + i * 3
            d.arc([cx - 7 + i // 2, y - 2, cx + 7 - i // 2, y + 4], 0, 180, fill=rgb(bc))
        for side in (-1, 1):
            d.line([(cx + side * 3, cy + 8), (cx + side * 4, cy + 12)], fill=rgb(bd))
            d.line([(cx + side * 2, cy + 13), (cx + side * 6, cy + 13)], fill=rgb(bd))
    else:
        #  its body, hunched, feathers down its front; its claws
        d.ellipse([cx - 8, cy - 6, cx + 8, cy + 10], fill=rgb(bc))
        d.chord([cx - 8, cy - 6, cx + 8, cy + 10], 20, 160, fill=rgb(bd))
        for i, y in enumerate(range(cy - 1, cy + 8, 3)):
            for x in range(cx - 5 + (i % 2) * 2, cx + 6, 4):
                d.line([(x - 1, y), (x, y + 1), (x + 1, y)], fill=rgb(fc))
        for side in (-1, 1):
            fx = cx + side * 4
            d.line([(fx, cy + 9), (fx, cy + 12)], fill=rgb("#e0b040"), width=2)
            d.line([(fx - 2, cy + 13), (fx + 2, cy + 13)], fill=rgb("#e0b040"))
            d.point([(fx - 2, cy + 14), (fx, cy + 14), (fx + 2, cy + 14)], fill=rgb(INK))
        #  its ruff
        for x in range(cx - 7, cx + 8, 3):
            d.ellipse([x - 2, cy - 9, x + 2, cy - 4], fill=rgb("#f3ecdc"))
        d.line([(cx - 6, cy - 4), (cx + 6, cy - 4)], fill=rgb("#c9bfa8"))
    #  its head, low between its shoulders: bald, wrinkled, a heavy brow over small eyes, and a hooked beak
    hy = cy - 12
    skin, skin_d = (bc, bd) if bones else ("#e08a8a", "#b45f66")
    d.rectangle([cx - 2, hy + 3, cx + 2, cy - 7], fill=rgb(skin_d))
    d.ellipse([cx - 6, hy - 6, cx + 6, hy + 5], fill=rgb(skin))
    d.chord([cx - 6, hy - 6, cx + 6, hy + 5], 30, 150, fill=rgb(skin_d))
    if not bones:
        d.point([(cx - 2, hy - 6), (cx + 1, hy - 7), (cx + 3, hy - 6)], fill=rgb("#f3ecdc"))
        d.line([(cx - 3, hy - 4), (cx - 1, hy - 5)], fill=rgb(skin_d))
        d.line([(cx + 1, hy - 5), (cx + 3, hy - 4)], fill=rgb(skin_d))
    for side in (-1, 1):
        ex = cx + side * 3
        if bones:
            d.ellipse([ex - 2, hy - 3, ex + 2, hy + 1], fill=rgb(SOCKET))
            d.point([(ex, hy - 1)], fill=rgb("#ff5a3a"))
        else:
            d.rectangle([ex - 1, hy - 2, ex + 1, hy], fill=rgb("#ffe27a"))
            d.point([(ex, hy - 1), (ex, hy)], fill=rgb(INK))
            d.line([(ex + side * 3, hy - 5), (ex - side * 2, hy - 3)], fill=rgb(INK), width=2)
    beak, beak_d = ("#d8cdb0", "#8a7c62") if bones else ("#f0d27a", "#b08a30")
    d.polygon([(cx - 2, hy), (cx + 2, hy), (cx + 2, hy + 5), (cx, hy + 8), (cx - 2, hy + 5)], fill=rgb(beak))
    d.line([(cx + 1, hy + 1), (cx + 1, hy + 5), (cx, hy + 7)], fill=rgb(beak_d))
    d.point([(cx, hy + 8)], fill=rgb(INK))
    d.point([(cx - 1, hy + 2)], fill=rgb(INK))
    return edged(im, shade(bd, -0.6) if not bones else shade(bd, -0.65))


def llama(land, step):
    """A llama, facing right, a good deal taller than Peek: a deep woolly body in curls on four legs with knees and cloven hooves, a tuft of
    a tail, a ruff at its chest, a long neck, and a head with two tall ears, a fringe, a pale muzzle with a split lip, and a heavy-lidded eye
    that is not impressed. Over its back a woven blanket, fringed, in the colour of what it spits (which is the land's), and a halter to match.
    `step` 0 and 1: standing, chewing a straw (its jaw, its ear and its tail move); 2: about to spit (its head drawn back and up, its ears laid
    back, its cheeks full, its lips pursed, a bead at them). In the wasteland it is its own bones, in what is left of its blanket."""
    im = Image.new("RGBA", LLAMA, (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    wool, dark = LLAMA_C[land]
    wet = WET[land]
    lite, deep, soft = shade(wool, 0.45), shade(dark, -0.28), shade(wool, -0.1)
    wind, chew = step == 2, 1 if step == 1 else 0
    hx, hy = (45, 16) if wind else (50, 19)
    if land == 5:
        bone, dk = wool, dark
        #  its tail, its legs (the far two darker): a thigh bone, a knee, a shin, a cloven hoof
        d.line([(9, 44), (6, 47 + chew), (5, 52 + chew)], fill=rgb(dk), width=2)
        for x, far in ((15, 1), (39, 1), (21, 0), (45, 0)):
            c = dk if far else bone
            d.line([(x, 58), (x - 1, 70)], fill=rgb(c), width=3)
            d.ellipse([x - 3, 68, x + 2, 73], fill=rgb(c))
            d.line([(x - 1, 73), (x + 1, 83)], fill=rgb(c), width=2)
            d.polygon([(x - 2, 83), (x + 3, 83), (x + 5, 87), (x - 2, 87)], fill=rgb(c))
            d.line([(x + 1, 84), (x + 2, 87)], fill=rgb(SOCKET))
        #  its hips, its shoulder blade, its ribs one by one, its breastbone, its spine with a spur on each bone of it
        d.ellipse([9, 43, 22, 57], fill=rgb(bone))
        d.ellipse([13, 48, 18, 53], fill=rgb(SOCKET))
        for i, x in enumerate(range(22, 41, 3)):
            lo = 63 - abs(i - 3)
            d.line([(x, 45), (x + 2, 52), (x + 1, lo - 3), (x - 1, lo)], fill=rgb(bone), width=2)
            d.line([(x + 2, 47), (x + 3, 52), (x + 2, lo - 3)], fill=rgb(dk))
        d.line([(23, 64), (40, 62)], fill=rgb(dk), width=2)
        d.polygon([(40, 44), (47, 43), (46, 58), (42, 60)], fill=rgb(bone))
        d.line([(43, 46), (44, 57)], fill=rgb(dk))
        for x in range(10, 47, 3):
            d.rectangle([x, 41, x + 1, 44], fill=rgb(bone))
            d.point([(x, 39), (x, 40)], fill=rgb(dk))
        #  what is left of its blanket, in rags
        rag = shade(wet, -0.25)
        d.polygon([(20, 38), (35, 38), (35, 50), (33, 54), (31, 49), (28, 56), (26, 50), (23, 53), (20, 47)], fill=rgb(rag))
        d.line([(20, 41), (35, 41)], fill=rgb(wet))
        d.line([(21, 45), (34, 45)], fill=rgb(shade(wet, 0.5)))
        d.rectangle([29, 43, 30, 44], fill=(0, 0, 0, 0))
        #  its neck, bone by bone
        for i in range(8):
            t = i / 7
            x, y = 46 + (hx - 2 - 46) * t, 42 + (hy + 9 - 42) * t
            d.rectangle([x - 2, y - 1, x + 2, y + 1], fill=rgb(bone if i % 2 == 0 else dk))
        #  its skull: a round of it, a long snout, a socket with a light in it, the hole of its nose, cracks, and teeth in both jaws
        gape = 3 if wind else chew
        d.polygon([(hx - 3, hy + 6), (hx + 15, hy + 7 + gape), (hx + 15, hy + 9 + gape), (hx + 2, hy + 11 + gape // 2), (hx - 4, hy + 9)], fill=rgb(dk))
        d.line([(hx - 2, hy + 7), (hx + 15, hy + 7 + gape)], fill=rgb(bone), width=2)
        if wind:
            d.polygon([(hx + 4, hy + 6), (hx + 14, hy + 6), (hx + 14, hy + 8)], fill=rgb(shade(wet, -0.3)))
        d.ellipse([hx - 8, hy - 8, hx + 7, hy + 6], fill=rgb(bone))
        d.polygon([(hx + 2, hy - 4), (hx + 17, hy - 1), (hx + 17, hy + 4), (hx + 3, hy + 6)], fill=rgb(bone))
        d.chord([hx - 8, hy - 8, hx + 7, hy + 6], 30, 150, fill=rgb(shade(bone, -0.12)))
        d.ellipse([hx - 2, hy - 5, hx + 5, hy + 2], fill=rgb(SOCKET))
        d.rectangle([hx + 1, hy - 2, hx + 2, hy - 1], fill=rgb("#ff5a3a"))
        d.polygon([(hx + 13, hy), (hx + 16, hy + 1), (hx + 13, hy + 2)], fill=rgb(SOCKET))
        d.line([(hx - 6, hy - 5), (hx - 3, hy - 3), (hx - 4, hy)], fill=rgb(dk))
        d.line([(hx + 7, hy - 2), (hx + 9, hy + 1)], fill=rgb(dk))
        for tx in range(hx + 6, hx + 17, 2):
            d.point([(tx, hy + 5)], fill=rgb("white"))
            d.point([(tx + 1, hy + 5)], fill=rgb(SOCKET))
            d.point([(tx, hy + 6 + gape)], fill=rgb("white"))
        for ex in (hx - 5, hx - 1):
            d.line([(ex - (2 if wind else 0), hy - 11), (ex, hy - 7)], fill=rgb(dk), width=2)
        if wind:
            d.ellipse([hx + 17, hy + 3, hx + 21, hy + 8], fill=rgb(wet))
            d.point([(hx + 18, hy + 4)], fill=rgb("white"))
        return edged(im, shade(dk, -0.65))

    def leg(x, far):
        c, cs = (dark, deep) if far else (wool, dark)
        d.polygon([(x - 4, 57), (x + 5, 57), (x + 3, 72), (x - 2, 72)], fill=rgb(c))
        d.rectangle([x - 2, 71, x + 2, 83], fill=rgb(c))
        d.line([(x - 2, 66), (x - 2, 83)], fill=rgb(cs))
        d.ellipse([x - 3, 68, x + 3, 74], fill=rgb(c))
        d.point([(x + 1, 70)], fill=rgb(lite if not far else c))
        d.ellipse([x - 3, 80, x + 4, 85], fill=rgb(c))
        d.arc([x - 3, 80, x + 4, 85], 20, 160, fill=rgb(cs))
        d.polygon([(x - 3, 84), (x + 4, 84), (x + 6, 87), (x - 3, 87)], fill=rgb("#3a2e2a"))
        d.line([(x + 1, 84), (x + 2, 87)], fill=rgb(INK))
        d.point([(x - 2, 85)], fill=rgb("#7a6a60"))
        if land == 4:
            d.line([(x - 3, 83), (x + 4, 83)], fill=rgb("#ff2bd6"))

    #  its tail: a tuft, that swings
    d.ellipse([3, 40 + chew, 13, 51 + chew], fill=rgb(wool))
    d.ellipse([2, 46 + chew * 2, 9, 56 + chew * 2], fill=rgb(dark))
    d.arc([4, 41 + chew, 12, 49 + chew], 180, 300, fill=rgb(lite))
    #  its far legs
    leg(15, True)
    leg(39, True)
    #  its body: curls of wool all round it, darker under its belly, lit along its back
    cx, cy, rx, ry = 29, 53, 20, 12
    for a in range(0, 360, 20):
        x, y = cx + rx * math.cos(math.radians(a)), cy + ry * math.sin(math.radians(a))
        d.ellipse([x - 5, y - 5, x + 5, y + 5], fill=rgb(dark if 20 < a < 160 else wool))
    d.ellipse([cx - rx, cy - ry, cx + rx, cy + ry], fill=rgb(wool))
    d.chord([cx - rx, cy - ry, cx + rx, cy + ry + 2], 15, 165, fill=rgb(dark))
    for x in range(12, 48, 6):
        d.ellipse([x - 4, 55, x + 3, 61], fill=rgb(wool))
    for row, y in enumerate(range(44, 66, 5)):
        for x in range(11 + (row % 2) * 4, 48, 8):
            if (x - cx) ** 2 / (rx - 2) ** 2 + (y + 2 - cy) ** 2 / (ry + 1) ** 2 < 1:
                d.arc([x, y, x + 5, y + 4], 0, 180, fill=rgb(deep if y > 58 else soft))
    d.arc([cx - rx + 2, cy - ry + 1, cx + rx - 8, cy + 4], 185, 280, fill=rgb(lite))
    d.arc([cx - rx + 3, cy - ry + 2, cx + rx - 8, cy + 4], 200, 250, fill=rgb(lite))
    #  its near legs
    leg(21, False)
    leg(45, False)
    for x in (21, 45):
        d.ellipse([x - 6, 54, x + 6, 62], fill=rgb(wool))
        d.arc([x - 5, 56, x + 5, 63], 20, 160, fill=rgb(soft))
    #  its neck: thick with wool, curls down the back of it, a shadow down its throat, and a ruff where it meets its chest
    mid = ((47 + hx) / 2 - 2, (48 + hy) / 2)
    d.line([(46, 50), mid, (hx - 1, hy + 5)], fill=rgb(wool), width=13)
    d.ellipse([mid[0] - 6, mid[1] - 6, mid[0] + 6, mid[1] + 6], fill=rgb(wool))
    d.line([(52, 47), (mid[0] + 6, mid[1] + 1), (hx + 5, hy + 8)], fill=rgb(dark), width=2)
    for i in range(5):
        t = (i + 0.5) / 5
        x, y = 41 + (hx - 7 - 41) * t - (2 if 0 < i < 4 else 0), 46 + (hy + 6 - 46) * t
        d.ellipse([x - 3, y - 3, x + 3, y + 3], fill=rgb(wool))
        d.arc([x - 3, y - 3, x + 3, y + 3], 150, 260, fill=rgb(lite))
        d.arc([x + 2, y - 1, x + 7, y + 4], 20, 170, fill=rgb(soft))
    for x, y, r in ((45, 50, 6), (50, 53, 5), (47, 57, 5), (52, 48, 4)):
        d.ellipse([x - r, y - r, x + r, y + r], fill=rgb(wool))
        d.arc([x - r, y - r, x + r, y + r], 20, 140, fill=rgb(dark))
    #  the blanket over its back: bands, a zigzag between them, diamonds, and a fringe with a bobble on every other thread
    b0, b1, bt, bb = 17, 36, 39, 57
    band, pale = shade(wet, -0.45), shade(wet, 0.6)
    d.polygon([(b0, bt + 1), (b0 + 3, bt - 1), (b1 - 3, bt - 1), (b1, bt + 1), (b1, bb), (b0, bb)], fill=rgb(wet))
    for y, c in ((bt + 1, band), (bt + 2, pale), (bt + 4, band), (bb - 5, band), (bb - 3, pale), (bb - 2, band)):
        d.line([(b0, y), (b1, y)], fill=rgb(c))
    for i, x in enumerate(range(b0, b1 + 1)):
        d.point([(x, bt + 7 + abs(i % 6 - 3))], fill=rgb("white"))
        d.point([(x, bt + 9 + abs(i % 6 - 3))], fill=rgb(band))
    for x in range(b0 + 3, b1, 6):
        d.point([(x, bb - 8), (x - 1, bb - 7), (x + 1, bb - 7), (x, bb - 6)], fill=rgb(pale))
    d.line([(b0, bt + 1), (b0, bb)], fill=rgb(band))
    d.line([(b1, bt + 1), (b1, bb)], fill=rgb(band))
    for i, x in enumerate(range(b0 + 1, b1, 3)):
        d.line([(x, bb + 1), (x, bb + 3)], fill=rgb(band))
        if i % 2 == 0:
            d.rectangle([x - 1, bb + 4, x + 1, bb + 5], fill=rgb(pale if land != 1 else wet))
    #  its ears, tall and curved (laid back as it draws breath; the near one flicks), pink inside
    for ex, far in ((hx - 6, True), (hx - 1, False)):
        if wind:
            tip = (ex - 9, hy - 11)
        else:
            tip = (ex - 1 + (0 if far else chew * 2), hy - 18)
        c = dark if far else wool
        d.polygon([(ex - 3, hy - 4), ((ex - 4 + tip[0]) / 2 - 1, (hy - 4 + tip[1]) / 2), tip, ((ex + 3 + tip[0]) / 2 + 1, (hy - 5 + tip[1]) / 2), (ex + 3, hy - 5)], fill=rgb(c))
        if not far:
            d.line([(ex, hy - 6), ((ex + tip[0]) / 2, (hy - 6 + tip[1]) / 2 + 1), (tip[0], tip[1] + 3)], fill=rgb("#ff9bb3"))
    #  its head: round, a fringe of curls on top, darker under its jaw
    d.ellipse([hx - 9, hy - 8, hx + 8, hy + 9], fill=rgb(wool))
    d.chord([hx - 9, hy - 8, hx + 8, hy + 9], 40, 150, fill=rgb(soft))
    for x, y in ((hx - 5, hy - 8), (hx - 1, hy - 10), (hx + 3, hy - 8)):
        d.ellipse([x - 3, y - 3, x + 3, y + 3], fill=rgb(lite))
        d.arc([x - 3, y - 3, x + 3, y + 3], 30, 150, fill=rgb(soft))
    #  its muzzle: pale, a dark nose with a slanted nostril, a split lip; chewing on a straw, or pursed with its cheeks full
    puff = 1 if wind else 0
    d.rounded_rectangle([hx + 3, hy - 2 - puff, hx + 17, hy + 8 + puff + chew], 5, fill=rgb(lite))
    d.arc([hx + 3, hy - 1, hx + 17, hy + 9 + puff + chew], 30, 150, fill=rgb(soft))
    d.rectangle([hx + 14, hy - 2 - puff, hx + 16, hy - 1 - puff], fill=rgb("#b98484" if land not in (3, 4) else deep))
    d.line([(hx + 14, hy + 1), (hx + 15, hy)], fill=rgb(INK))
    if wind:
        d.ellipse([hx + 3, hy - 1, hx + 13, hy + 10], fill=rgb(lite))
        d.arc([hx + 3, hy - 1, hx + 13, hy + 10], 20, 130, fill=rgb(soft))
        d.point([(hx + 6, hy + 2), (hx + 7, hy + 2), (hx + 6, hy + 3)], fill=rgb("white"))
        d.ellipse([hx + 15, hy + 2, hx + 18, hy + 6], fill=rgb(INK))
        d.ellipse([hx + 18, hy + 1, hx + 23, hy + 6], fill=rgb(wet))
        d.arc([hx + 18, hy + 1, hx + 23, hy + 6], 20, 130, fill=rgb(shade(wet, -0.35)))
        d.point([(hx + 19, hy + 2), (hx + 20, hy + 2)], fill=rgb("white"))
    else:
        d.line([(hx + 16, hy + 1), (hx + 16, hy + 3), (hx + 14, hy + 5)], fill=rgb(INK))
        d.line([(hx + 7, hy + 5 + chew), (hx + 14, hy + 5)], fill=rgb(INK))
        d.point([(hx + 6, hy + 4 + chew)], fill=rgb(INK))
        d.point([(hx + 12, hy + 6), (hx + 13, hy + 6)], fill=rgb("white"))
        d.line([(hx + 10, hy + 6), (hx + 14 - chew * 2, hy + 11), (hx + 16 - chew * 3, hy + 14)], fill=rgb("#d9c070"))
    #  its halter, in the colour of its blanket, with a bobble at its cheek
    d.line([(hx + 5, hy - 3 - puff), (hx + 6, hy + 8 + puff)], fill=rgb(wet), width=2)
    d.line([(hx - 7, hy + 4), (hx + 5, hy + 5)], fill=rgb(wet))
    d.ellipse([hx - 9, hy + 3, hx - 5, hy + 7], fill=rgb(wet))
    d.point([(hx - 8, hy + 4)], fill=rgb("white"))
    #  its eye: big, half shut under a heavy lid with lashes, and a brow (flat: it is not impressed; down, as it draws breath)
    d.rectangle([hx - 3, hy - 4, hx + 2, hy + 1], fill=rgb("white"))
    d.rectangle([hx - 1, hy - 3, hx + 2, hy + 1], fill=rgb("#ff4d5e" if land in (3, 4) else INK))
    d.point([(hx + 1, hy - 2)], fill=rgb("white"))
    d.rectangle([hx - 3, hy - 4, hx + 2, hy - 3], fill=rgb(dark))
    d.line([(hx - 5, hy - 1), (hx - 3, hy - 2), (hx + 3, hy - 2)], fill=rgb(INK))
    d.line([(hx - 3, hy + 2), (hx + 1, hy + 2)], fill=rgb(soft))
    d.line([(hx - 4, hy - 7 - puff), (hx + 3, hy - 6 + puff * 2)], fill=rgb(INK), width=2)
    #  what its land lays on it: a flower at its ear, snow, embers in its wool, neon along its ear
    if land == 0:
        fx, fy = hx - 6, hy - 5
        d.point([(fx, fy - 1), (fx - 1, fy), (fx + 1, fy), (fx, fy + 1)], fill=rgb("#ff7ab0"))
        d.point([(fx, fy)], fill=rgb("#ffd84a"))
    if land == 1:
        d.line([(14, 40), (b0 - 1, 39)], fill=rgb("white"), width=2)
        d.line([(b0 + 3, bt - 1), (b1 - 3, bt - 1)], fill=rgb("white"), width=2)
        d.line([(b1 + 1, 40), (42, 42)], fill=rgb("white"), width=2)
        d.line([(hx - 6, hy - 11), (hx + 4, hy - 11)], fill=rgb("white"), width=2)
    if land == 3:
        for x, y in ((10, 50), (14, 60), (26, 63), (40, 52), (38, 62), (mid[0], mid[1] + 3), (hx - 4, hy + 1), (44, 66), (20, 66)):
            d.point([(x, y)], fill=rgb("#ffb040"))
            d.point([(x + 1, y), (x, y + 1)], fill=rgb("#ff5a1a"))
    if land == 4:
        d.line([(hx - 3, hy - 7), (hx - 2 + chew, hy - 15)] if not wind else [(hx - 4, hy - 6), (hx - 9, hy - 9)], fill=rgb("#ff2bd6"))
        for x in range(12, 46, 8):
            d.point([(x, 64 - abs(x - 29) // 6)], fill=rgb("#35e8ff"))
    return edged(im, shade(dark, -0.65))


def burr(land, step):
    """A burr: a ball that is all spikes, rolling (the spikes of `step` 1 are half a spike on from those of 0), with a scowl that stays upright."""
    im = Image.new("RGBA", BURR, (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    bc, bd, tip = BURR_C[land]
    bones = land == 5
    cx, cy = 18.5, 19.5
    n = 10
    for i in range(n):
        a = math.radians(i * 360 / n + step * 18 - 90)
        b1, b2 = a - 0.3, a + 0.3
        d.polygon([(cx + 11 * math.cos(b1), cy + 11 * math.sin(b1)), (cx + 18 * math.cos(a), cy + 18 * math.sin(a)), (cx + 11 * math.cos(b2), cy + 11 * math.sin(b2))], fill=rgb(bd))
        d.line([(cx + 13 * math.cos(a), cy + 13 * math.sin(a)), (cx + 17.5 * math.cos(a), cy + 17.5 * math.sin(a))], fill=rgb(tip))
    d.ellipse([cx - 12, cy - 12, cx + 12, cy + 12], fill=rgb(bc))
    d.chord([cx - 12, cy - 12, cx + 12, cy + 12], 10, 170, fill=rgb(shade(bc, -0.2)))
    d.ellipse([cx - 9, cy - 10, cx - 2, cy - 5], fill=rgb(shade(bc, 0.3)))
    #  short spikes on its face, too
    for i in range(5):
        a = math.radians(i * 72 + step * 36 + 20)
        x, y = cx + 8 * math.cos(a), cy + 8 * math.sin(a)
        d.line([(x, y), (x + 2 * math.cos(a), y + 2 * math.sin(a))], fill=rgb(bd))
    for side in (-1, 1):
        ex = round(cx) + side * 5
        ey = round(cy) - 1
        if bones:
            d.ellipse([ex - 3, ey - 3, ex + 3, ey + 3], fill=rgb(SOCKET))
            d.point([(ex, ey)], fill=rgb("#ff5a3a"))
        else:
            d.ellipse([ex - 3, ey - 3, ex + 3, ey + 3], fill=rgb("white"))
            d.rectangle([ex - 1, ey - 1, ex + 1, ey + 1], fill=rgb("#ff4d5e" if land in (3, 4) else INK))
            d.line([(ex + side * 4, ey - 6), (ex - side * 3, ey - 3)], fill=rgb(INK), width=2)
    d.line([(cx - 4, cy + 7), (cx - 2, cy + 5), (cx + 3, cy + 5), (cx + 5, cy + 7)], fill=rgb(SOCKET if bones else INK))
    d.point([(cx - 2, cy + 6), (cx + 3, cy + 6)], fill=rgb("white"))
    if land == 1:
        d.chord([cx - 10, cy - 13, cx + 10, cy - 4], 180, 360, fill=rgb("white"))
    return edged(im, shade(bd, -0.6))


#  What falls from above, a picture for each land: a pine cone, an icicle, a rock, a stalactite, a lit sign torn off its wall, a rib.
FALLER = (26, 44)


def faller(land):
    im = Image.new("RGBA", FALLER, (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    cx = 13
    if land == 0:
        #  a pine cone, point down: rows of scales
        d.line([(cx, 4), (cx, 9)], fill=rgb("#5a3a1c"), width=2)
        for row in range(6):
            y = 10 + row * 5
            half = (9, 11, 10, 8, 6, 3)[row]
            d.ellipse([cx - half, y - 3, cx + half, y + 5], fill=rgb("#8a5a2c"))
            for x in range(cx - half + 2, cx + half, 5):
                d.arc([x - 3, y - 1, x + 3, y + 5], 0, 180, fill=rgb("#c98a4a"))
        return edged(im, "#3a2410")
    if land == 2:
        #  a rock, sandstone
        d.polygon([(4, 16), (10, 7), (19, 9), (23, 18), (22, 30), (15, 37), (6, 33), (3, 24)], fill=rgb("#c98a52"))
        d.polygon([(4, 16), (10, 7), (19, 9), (14, 15)], fill=rgb("#e9b27a"))
        d.polygon([(22, 30), (15, 37), (6, 33), (13, 27)], fill=rgb("#9a6238"))
        d.line([(9, 19), (13, 23), (11, 28)], fill=rgb("#7a4a26"))
        return edged(im, "#4a2a14")
    if land == 4:
        #  a sign off a wall: a dark box, a lit tube round it, a spark at a torn wire
        d.line([(8, 2), (9, 8)], fill=rgb("#8a93a3"))
        d.line([(18, 3), (17, 8)], fill=rgb("#8a93a3"))
        d.rounded_rectangle([3, 8, 22, 38], 3, fill=rgb("#1a1630"))
        d.rounded_rectangle([5, 10, 20, 36], 2, outline=rgb("#ff2bd6"))
        for y, wd in ((15, 9), (20, 6), (25, 10), (30, 5)):
            d.line([(8, y), (8 + wd, y)], fill=rgb("#35e8ff"))
        d.point([(7, 1), (10, 3), (19, 1)], fill=rgb("#fff2a0"))
        return edged(im, "#0c0a1a")
    #  a spike, point down: ice, hot rock, or a rib of bone
    base, lit, dark, line = {1: ("#bfe6ff", "#ffffff", "#7fb6e0", "#3a6a9a"), 3: ("#5a4048", "#8a6a70", "#2f1f26", "#170d12"), 5: ("#e9dfc6", "#fffaf0", "#a8997c", "#4a3f30")}[land]
    d.polygon([(4, 3), (22, 3), (19, 18), (cx + 1, 42), (cx - 1, 42), (7, 18)], fill=rgb(base))
    d.polygon([(4, 3), (9, 3), (10, 18), (cx - 1, 42), (7, 18)], fill=rgb(lit))
    d.polygon([(18, 3), (22, 3), (19, 18), (cx + 1, 42), (16, 20)], fill=rgb(dark))
    if land == 3:
        d.line([(12, 8), (14, 16), (12, 24), (13, 34)], fill=rgb("#ff7a2a"))
        d.point([(13, 41), (13, 42)], fill=rgb("#ffd84a"))
    if land == 5:
        for y in (10, 18, 26):
            d.line([(9, y), (17, y + 1)], fill=rgb(dark))
    if land == 1:
        d.point([(9, 8), (10, 14)], fill=rgb("white"))
    return edged(im, line)


#  What leaps out of a pit: a blob of what the pit is full of (lava; in the city what is lit; in the wasteland what is green), its point
#  behind it. Two pictures of it going up, two coming down.
LEAPER = (26, 34)


def leaper(col, step, down):
    im = Image.new("RGBA", LEAPER, (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    cx = 13
    hot = shade(col, 0.6)
    wob = (0, 1)[step]
    #  (its point is behind it: under it on the way up, over it on the way down; its face stays the right way up)
    d.ellipse([cx - 10 + wob, 3, cx + 10 - wob, 22 + wob], fill=rgb(col))
    d.polygon([(cx - 8 + wob, 16), (cx + (2 if step else -2), 33), (cx + 8 - wob, 16)], fill=rgb(col))
    d.point([(cx + (5 if step else -6), 27), (cx + (-4 if step else 4), 31)], fill=rgb(hot))
    if down:
        im = im.transpose(Image.FLIP_TOP_BOTTOM)
        d = ImageDraw.Draw(im)
    top = 11 if down else 3
    d.ellipse([cx - 7, top + 2, cx + 5, top + 13], fill=rgb(hot))
    d.ellipse([cx - 5, top + 3, cx, top + 7], fill=rgb("white"))
    for side in (-1, 1):
        ex = cx + side * 4
        d.rectangle([ex - 1, top + 8, ex + 1, top + 11], fill=rgb(INK))
        d.line([(ex + side * 3, top + 5), (ex - side * 2, top + 7)], fill=rgb(INK))
    d.line([(cx - 2, top + 15), (cx + 2, top + 15)], fill=rgb(INK))
    return edged(im, shade(col, -0.6))


def cracks(n):
    """What is drawn over a ledge that crumbles: cracks down through it, one tile's worth (two sorts)."""
    im = Image.new("RGBA", (24, 20), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    dark, lit = (20, 12, 16, 210), (255, 255, 255, 70)
    for pts in ([[(5, 0), (7, 5), (4, 9), (8, 14), (6, 19)], [(17, 0), (15, 4), (18, 8), (16, 12)], [(7, 5), (11, 7)]] if n == 0 else [[(11, 0), (9, 6), (13, 10), (10, 15), (12, 19)], [(20, 0), (21, 5), (19, 9)], [(13, 10), (17, 12)], [(3, 0), (4, 4)]]):
        d.line(pts, fill=dark)
        d.line([(x + 1, y) for x, y in pts], fill=lit)
    return im


def drop(n):
    """A drop of what a llama spits (white: the game gives it its colour), and three pictures of its splash."""
    im = Image.new("RGBA", (12, 12), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    if n == 0:
        d.ellipse([2, 2, 9, 9], fill=(255, 255, 255, 255))
        d.point([(4, 4)], fill=(255, 255, 255, 255))
        d.ellipse([3, 3, 8, 8], fill=(225, 240, 255, 255))
        d.point([(4, 4), (5, 4)], fill=(255, 255, 255, 255))
        return edged(im, "#2a5a8a")
    r = 1 + n
    for a in range(0, 181, 45):
        x, y = 5.5 + (r + 1.5) * math.cos(math.radians(a)), 10 - (r + 1.5) * math.sin(math.radians(a)) * 0.9
        d.rectangle([x - 0.5, y - 0.5, x + (0.5 if n < 3 else 0), y + (0.5 if n < 3 else 0)], fill=(235, 245, 255, 255 if n < 3 else 170))
    return im


def mask(lean=0, small=False):
    """What Akane finds where Peek finds catnip: an oni's mask. A red face, two pale horns, gold eyes under a black scowl, and a grin with
    a fang at each end. (`small`: 16 across, for beside how long it lasts.) `lean` tips its horns a little, as what is in a bubble rocks."""
    if small:
        im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
        d = ImageDraw.Draw(im)
        for side in (-1, 1):
            d.polygon([(7.5 + side * 3, 5), (7.5 + side * 6, 0), (7.5 + side * 6, 5)], fill=rgb("#f3e6c8"))
        d.rounded_rectangle([2, 4, 13, 14], 4, fill=rgb("#d8202f"))
        d.line([(3, 6), (6, 8)], fill=rgb("#1a1422"))
        d.line([(12, 6), (9, 8)], fill=rgb("#1a1422"))
        d.point([(5, 9), (10, 9)], fill=rgb("#ffd84a"))
        d.line([(5, 12), (10, 12)], fill=rgb("#1a1422"))
        d.point([(5, 11), (10, 11)], fill=rgb("white"))
        return edged(im, "#1a1422")
    im = Image.new("RGBA", (27, 29), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    cx = 13
    #  its horns, banded with red as her own are
    for side in (-1, 1):
        tip = (cx + side * 10 + lean, 0)
        d.polygon([(cx + side * 4, 9), tip, (cx + side * 10, 10)], fill=rgb("#f3e6c8"))
        d.line([(cx + side * 9, 9), (tip[0], 2)], fill=rgb("#c9b58a"))
        d.line([(cx + side * 6, 6), (cx + side * 10, 6)], fill=rgb("#d8202f"))
    #  its face: wide at the brow, a jaw under it
    d.rounded_rectangle([2, 7, 24, 22], 7, fill=rgb("#d8202f"))
    d.rounded_rectangle([6, 16, 20, 27], 5, fill=rgb("#d8202f"))
    d.line([(6, 9), (15, 8)], fill=rgb("#ff6a5a"))                       # a light across its brow
    d.line([(8, 26), (18, 26)], fill=rgb("#8a0f1e"))                     # and the shade under its jaw
    d.line([(3, 14), (3, 19)], fill=rgb("#8a0f1e"))
    d.line([(23, 14), (23, 19)], fill=rgb("#8a0f1e"))
    for side in (-1, 1):
        ex = cx + side * 5
        d.rectangle([ex - 2, 14, ex + 2, 16], fill=rgb("#1a1422"))
        d.rectangle([ex - 1, 14, ex + 1, 15], fill=rgb("#ffd84a"))
        d.point([(ex, 15)], fill=rgb("#1a1422"))
        d.line([(cx + side * 9, 10), (cx + side * 2, 13)], fill=rgb("#1a1422"), width=2)   # its scowl
    d.point([(cx - 1, 18), (cx + 1, 18)], fill=rgb("#8a0f1e"))           # its nose
    #  its grin: black, a row of teeth, and a fang up from each end
    d.rectangle([7, 21, 19, 23], fill=rgb("#1a1422"))
    for x in range(9, 18, 2):
        d.point([(x, 22)], fill=rgb("white"))
    for side in (-1, 1):
        fx = cx + side * 6
        d.polygon([(fx - 1, 23), (fx, 19), (fx + 1, 23)], fill=rgb("white"))
    return edged(im, "#1a1422")


def wing(up, small=False):
    """A little white wing, as on the winged boots: three feathers fanned back from where it is fixed (its right end), raised or lowered.
    (`small`: for her own ankles, and for the small picture of the boots.)"""
    w, h = (10, 9) if small else (17, 16)
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    bx, by = w - 2, h - 3 if up else 3
    way = -1 if up else 1
    long = (7.0, 6.0, 4.5) if small else (13.0, 11.5, 8.5)
    for n, far in reversed(list(enumerate(long))):
        a = math.radians((52, 26, 2)[n] if up else (38, 16, -6)[n])
        tx, ty = bx - far * math.cos(a), by + way * far * math.sin(a)
        nx, ny = math.sin(a) * (1.3 if small else 2.4), way * math.cos(a) * (1.3 if small else 2.4)
        d.polygon([(bx, by), (tx + nx * 0.6, ty + ny * 0.2), (tx, ty), (bx + nx, by + ny)], fill=rgb("#ffffff"))
        if not small:
            d.line([(bx - 1, by + ny * 0.7), (tx + nx * 0.7, ty + ny * 0.5)], fill=rgb("#b9c8ee"))
    return edged(im, "#3a2f5c")


def boots(up):
    """The winged boots: a stout little boot, turned over at the top, a gold buckle on it, and a wing at its heel."""
    im = Image.new("RGBA", (32, 28), (0, 0, 0, 0))
    b = Image.new("RGBA", (20, 21), (0, 0, 0, 0))
    d = ImageDraw.Draw(b)
    d.rectangle([4, 3, 11, 14], fill=rgb("#c8452f"))                       # its leg
    d.rounded_rectangle([4, 10, 17, 17], 3, fill=rgb("#c8452f"))           # and its foot, round at the toe
    d.rectangle([4, 13, 8, 17], fill=rgb("#c8452f"))
    d.line([(5, 6), (5, 14)], fill=rgb("#8e2a28"))                         # the shade at its heel
    d.line([(10, 6), (10, 10)], fill=rgb("#f0795a"))                       # and the light down its front, and on its toe
    d.line([(12, 11), (15, 11)], fill=rgb("#f0795a"))
    d.rounded_rectangle([3, 1, 12, 5], 1, fill=rgb("#fff0d8"))             # its top, turned over
    d.line([(4, 5), (11, 5)], fill=rgb("#d8bd98"))
    d.rectangle([4, 17, 17, 18], fill=rgb("#5a2a2c"))                      # its sole
    d.line([(6, 11), (11, 11)], fill=rgb("#7a2026"))
    d.rectangle([8, 10, 10, 12], fill=rgb("#ffd84a"))                      # its buckle
    d.point([(9, 11)], fill=rgb("#a85a00"))
    b = edged(b, INK)
    im.alpha_composite(b, (12, 6))
    im.alpha_composite(wing(up), (1, 4 if up else 13))
    return im


def boots_small():
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rectangle([7, 4, 10, 12], fill=rgb("#c8452f"))
    d.rounded_rectangle([7, 9, 14, 13], 1, fill=rgb("#c8452f"))
    d.rectangle([6, 3, 11, 5], fill=rgb("#fff0d8"))
    d.point([(9, 9)], fill=rgb("#ffd84a"))
    im = edged(im, "#101622")
    im.alpha_composite(wing(True, True), (0, 2))
    return im


#  What is picked up, each in its bubble: catnip, a star, a shark. (Akane's are made at the end: a mask for the catnip, a katana for the shark.) Two pictures of each (what is in the bubble rocks).
ITEM = 42
ITEMS = [("nip", "#63e6a0"), ("star", "#ffd84a"), ("shark", "#6fb7e8")]


def item(kind, tint, step):
    im = Image.new("RGBA", (ITEM, ITEM), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    m = ITEM // 2
    t = rgb(tint)[:3]
    d.ellipse([0, 0, ITEM - 1, ITEM - 1], fill=t + (60,))
    d.ellipse([2, 2, ITEM - 3, ITEM - 3], fill=(255, 255, 255, 190))
    d.ellipse([3, 3, ITEM - 4, ITEM - 4], fill=tuple(round(v * 0.35 + 255 * 0.65) for v in t) + (110,))
    d.line([(10, 8), (15, 6)], fill=(255, 255, 255, 230), width=2)
    d.point([(8, 11)], fill=(255, 255, 255, 230))
    lean = (-1, 1)[step]
    if kind == "star":
        pts = []
        for n in range(10):
            a = math.radians(n * 36 - 90 + lean * 9)
            r = 12 if n % 2 == 0 else 5.5
            pts.append((m + r * math.cos(a), m + 1 + r * math.sin(a)))
        d.polygon(pts, fill=rgb("#ffd84a"), outline=rgb("#a85a00"))
        d.point([(m - 3, m), (m + 3, m)], fill=rgb(INK))
        d.line([(m - 2, m + 3), (m, m + 4), (m + 2, m + 3)], fill=rgb(INK))
    elif kind == "katana":
        im.alpha_composite(katana(42 + lean * 7, ITEM, 0.62, 19))
    elif kind == "mask":
        im.alpha_composite(mask(lean), (m - 13, m - 14))
    elif kind == "boots":
        im.alpha_composite(boots(step == 0), (m - 18, m - 15))
    elif kind == "shark":
        y = m + lean
        d.polygon([(m + 6, y), (m + 14, y - 6), (m + 11, y), (m + 14, y + 5)], fill=rgb("shark_d"))
        d.polygon([(m - 3, y - 5), (m + 2, y - 12), (m + 5, y - 5)], fill=rgb("shark_d"))
        d.ellipse([m - 13, y - 6, m + 9, y + 6], fill=rgb("shark"))
        d.chord([m - 13, y - 6, m + 9, y + 6], 20, 160, fill=rgb("belly"))
        d.line([(m - 12, y + 2), (m - 5, y + 2)], fill=rgb(INK))
        for n in range(3):
            d.point([(m - 11 + n * 2, y + 3)], fill=rgb("white"))
        d.rectangle([m - 8, y - 3, m - 7, y - 2], fill=rgb(INK))
        d.line([(m - 1, y - 2), (m - 1, y + 1)], fill=rgb("shark_dd"))
        d.line([(m + 1, y - 2), (m + 1, y + 1)], fill=rgb("shark_dd"))
    else:
        #  catnip: a sprig, a leaf to each side all the way up and one at its tip
        top = (m + lean * 2, m - 12)
        d.line([(m, m + 12), (m, m), top], fill=rgb("#2f8a58"), width=2)
        for n in range(3):
            y = m + 8 - n * 6
            x = m + lean * n * 0.6
            for side in (-1, 1):
                d.polygon([(x, y), (x + side * 8, y - 5), (x + side * 7, y - 1), (x + side * 2, y + 1)], fill=rgb("#63e6a0"))
                d.line([(x, y), (x + side * 6, y - 3)], fill=rgb("#2f8a58"))
        d.polygon([top, (top[0] - 3, top[1] + 5), (top[0] + 3, top[1] + 5)], fill=rgb("#63e6a0"))
    return im


#  What is in the way. A pool (of lava; in the city a vat of something lit, in the wasteland of something green): as long as the game
#  wants, so in three pieces (its left end, 8 across; its middle, 16, laid end to end; its right end, 8), four pictures of it bubbling.
POOL = (32, 24)
POOLS = ["#ff6a2a", "#35e8ff", "#a6d63a"]


def pool(col, step):
    w, h = POOL
    im = Image.new("RGBA", POOL, (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    hot = shade(col, 0.7)
    d.rounded_rectangle([0, 3, w - 1, h - 1], 6, fill=rgb("#2a1512"))
    d.rounded_rectangle([3, 3, w - 4, h - 5], 5, fill=rgb(shade(col, -0.5)))
    d.rounded_rectangle([4, 3, w - 5, 14], 4, fill=rgb(col))
    d.line([(5, 3), (w - 6, 3)], fill=rgb(shade(col, 0.35)))
    #  (its middle: what moves, and comes round again every 16)
    for x0, y, n in ((2 + 4 * step, 7, 6), (10 + 4 * step, 11, 4)):
        for i in range(n):
            d.point([(8 + (x0 + i) % 16, y)], fill=rgb(hot))
    for bx, ph in ((4, step), (12, (step + 2) % 4)):
        if ph == 3:
            d.point([(8 + bx - 2, 2), (8 + bx + 2, 2), (8 + bx, 0)], fill=rgb(hot))
        else:
            d.ellipse([8 + bx - ph, 4 - ph, 8 + bx + ph, 4 + ph], fill=rgb(hot), outline=rgb("white") if ph == 2 else None)
    return im


#  Over the ice the pool is a bed of icicles, points up: four of them (and the same four with a glint), 10 across.
ICE = (10, 26)


def icicle(n, glint):
    im = Image.new("RGBA", ICE, (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    tall = (16, 22, 19, 25)[n]
    d.polygon([(0, 25), (5, 25 - tall), (9, 25)], fill=rgb("#9fd2f2"))
    d.polygon([(0, 25), (5, 25 - tall), (4, 25)], fill=rgb("#eaf7ff"))
    d.line([(6, 27 - tall), (9, 25)], fill=rgb("#6fa8d0"))
    if glint:
        gx, gy = 4, 29 - tall
        d.line([(gx - 2, gy), (gx + 2, gy)], fill=rgb("white"))
        d.line([(gx, gy - 2), (gx, gy + 2)], fill=rgb("white"))
    return im


#  A sprinkler: its foot (its lamp dark, then lit), and its jet in two pieces, two pictures of each: the head of it (24 across) and a length
#  of it (16 across and high), laid one on another as high as it goes.
def sprinkler(lit):
    im = Image.new("RGBA", (24, 12), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle([1, 8, 22, 11], 1, fill=rgb("#5a6270"))
    d.rounded_rectangle([7, 3, 16, 9], 2, fill=rgb("#8a93a3"))
    d.line([(8, 4), (8, 8)], fill=rgb("#b9c0cc"))
    d.rectangle([9, 0, 14, 2], fill=rgb("#ff4d5e" if lit else "#2b313c"))
    return edged(im, "#2b313c")


def jet(head, step):
    w = 24 if head else 16
    im = Image.new("RGBA", (w, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    m = w // 2
    water, pale = rgb("#5cc8ff")[:3] + (215,), (255, 255, 255, 235)
    top = 5 if head else 0
    if head:
        d.ellipse([m - 9, 1, m + 8, 11], fill=pale)
        d.ellipse([m - 7, 3, m + 6, 12], fill=water)
        for dx, dy in ((-11, 6 + 3 * step), (10, 4 + 4 * step), (-9, 12 - 2 * step), (9, 12 - step)):
            d.point([(m + dx, dy)], fill=water)
    d.rectangle([m - 7, top, m + 6, 15], fill=water)
    for y in range(top, 16):
        x = m - 2 + ((y // 2 + step) % 2)
        d.line([(x, y), (x + 3, y)], fill=pale)
        if (y + step * 2) % 4 == 0:
            d.point([(m - 6, y), (m + 5, y + 1 if y < 15 else y)], fill=pale)
    return im


#  A cushion (at rest, pressed, sprung), and the two arrows over it that say what it does (two pictures: they bob).
def cushion(how):
    im = Image.new("RGBA", (48, 22), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    col = "#ff7aa8"
    x0, y0, x1 = ((3, 7, 44), (1, 12, 46), (7, 2, 40))[how]
    d.ellipse([x0 - 1, y0 + 3, x1 + 1, 21], fill=rgb(shade(col, -0.3)))
    d.ellipse([x0, y0, x1, 19], fill=rgb(col))
    d.ellipse([x0 + 7, y0 + 1, x0 + 22, y0 + 5], fill=rgb(shade(col, 0.35)))
    for n in (-2, -1, 1, 2):
        d.line([(24 + n * 7, y0 + 3 + abs(n)), (24 + n * 9, 18 - abs(n))], fill=rgb(shade(col, -0.3)))
    d.rectangle([22, (y0 + 19) // 2 - 1, 25, (y0 + 19) // 2], fill=rgb("#ffe08a"))
    return edged(im, shade(col, -0.55))


def arrows(step):
    im = Image.new("RGBA", (14, 22), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    for n, a in ((0, 200), (1, 120)):
        y = 14 - n * 9 - step * 2
        d.line([(1, y + 5), (6, y), (7, y), (12, y + 5)], fill=(255, 255, 255, a), width=2)
    return im


#  A cactus: a ribbed trunk with two arms, spines, and a flower. Green, and (in the wasteland) dead and grey.
def cactus(col):
    im = Image.new("RGBA", (32, 56), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    dark = shade(col, -0.3)
    for pts in ([(16, 36), (6, 36), (6, 24)], [(16, 28), (26, 28), (26, 13)]):
        d.line(pts, fill=rgb(col), width=7, joint="curve")
        x, y = pts[-1]
        d.ellipse([x - 3, y - 4, x + 3, y + 2], fill=rgb(col))
        d.line([(x + 2, y), (x + 2, pts[1][1] - 2)], fill=rgb(dark))
    d.rounded_rectangle([10, 6, 22, 55], 6, fill=rgb(col))
    d.rectangle([19, 9, 21, 54], fill=rgb(shade(col, -0.14)))
    for x in (13, 17):
        d.line([(x, 9), (x, 54)], fill=rgb(dark))
    d.line([(11, 10), (11, 50)], fill=rgb(shade(col, 0.25)))
    for n in range(8):
        side = 1 if n % 2 else -1
        y = 50 - n * 5
        d.line([(16 + side * 7, y), (16 + side * 10, y - 1)], fill=rgb("white"))
    for n in range(5):
        a = math.radians(n * 72)
        d.rectangle([16 + round(3 * math.cos(a)) - 1, 4 + round(3 * math.sin(a)) - 1, 16 + round(3 * math.cos(a)), 4 + round(3 * math.sin(a))], fill=rgb("#ff7aa8"))
    d.point([(16, 4), (15, 4)], fill=rgb("#ffd84a"))
    return edged(im, shade(col, -0.6))


#  What is over the view. A heart: whole, lost, and four of it on its way back (filling from its foot).
HEART = ["..XXX.....XXX..",
         ".XXXXX...XXXXX.",
         "XXXXXXX.XXXXXXX",
         "XXXXXXXXXXXXXXX",
         "XXXXXXXXXXXXXXX",
         "XXXXXXXXXXXXXXX",
         ".XXXXXXXXXXXXX.",
         "..XXXXXXXXXXX..",
         "...XXXXXXXXX...",
         "....XXXXXXX....",
         ".....XXXXX.....",
         "......XXX......",
         ".......X......."]


def heart(full):
    """`full`: how many of its 13 rows, from the foot, are red (the rest are a shadow of it)."""
    im = Image.new("RGBA", (18, 16), (0, 0, 0, 0))
    red, lost = rgb("#ff5c8a"), (224, 230, 242, 70)
    for y, row in enumerate(HEART):
        for x, ch in enumerate(row):
            if ch == "X":
                on = y >= 13 - full
                col = red if on else lost
                if on and (x + y >= 20 or (y >= 9 and x >= 9)):
                    col = rgb(shade("#ff5c8a", -0.22))
                im.putpixel((x + 1, y + 1), col)
    if full >= 12:
        for x, y in ((3, 3), (4, 3), (3, 4), (4, 2)):
            im.putpixel((x, y), rgb("#ffd0de"))
    return edged(im, "#101622") if full else im


def small(kind):
    """What she has picked up, small, beside how long it lasts."""
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    if kind == "nip":
        d.line([(7, 14), (7, 3)], fill=rgb("#2f8a58"))
        for y in (11, 8, 5):
            d.line([(7, y), (3, y - 2)], fill=rgb("#63e6a0"), width=2)
            d.line([(8, y), (12, y - 2)], fill=rgb("#63e6a0"), width=2)
        d.rectangle([7, 1, 8, 3], fill=rgb("#b48cff"))
    elif kind == "star":
        d.polygon(star_pts(7.5, 8, 6.5, 2.8, 0), fill=rgb("#ffd84a"))
        d.point([(6, 8), (9, 8)], fill=rgb(INK))
    elif kind == "shark":
        d.polygon([(4, 8), (1, 4), (2, 8), (1, 12)], fill=rgb("shark_d"))
        d.polygon([(6, 5), (8, 1), (10, 5)], fill=rgb("shark_d"))
        d.ellipse([3, 4, 14, 11], fill=rgb("shark"))
        d.chord([3, 4, 14, 11], 10, 170, fill=rgb("belly"))
        d.point([(12, 7)], fill=rgb(INK))
        d.line([(10, 9), (14, 9)], fill=rgb(INK))
    else:
        #  a note, for the song's name
        d.ellipse([2, 10, 6, 13], fill=rgb("white"))
        d.line([(6, 11), (6, 2)], fill=rgb("white"))
        d.line([(6, 2), (9, 4), (9, 6)], fill=rgb("white"))
    return edged(im, "#101622")


def star_pts(cx, cy, r, r2, turn):
    return [(cx + (r if n % 2 == 0 else r2) * math.cos(math.radians(n * 36 - 90 + turn)), cy + (r if n % 2 == 0 else r2) * math.sin(math.radians(n * 36 - 90 + turn))) for n in range(10)]


def burst_star(col, r, turn):
    """A plain star, for a burst of them: gold or white, big or small, upright or turned."""
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    ImageDraw.Draw(im).polygon(star_pts(7.5, 7.5, r, r * 0.45, turn), fill=rgb(col))
    return edged(im, "#a85a00") if r > 4 else im


def switch(at):
    """The switch on the title card: off, half way, on."""
    im = Image.new("RGBA", (28, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    track = ("#4e647f", "#a69db0", "#fed6e1")[at]
    d.rounded_rectangle([1, 2, 26, 13], 6, fill=rgb(track))
    d.line([(6, 3), (21, 3)], fill=rgb(shade(track, -0.25)))
    kx = (7, 13, 20)[at]
    d.ellipse([kx - 5, 3, kx + 5, 12], fill=rgb("#e0e6f2"))
    d.line([(kx - 2, 5), (kx + 1, 5)], fill=rgb("white"))
    d.line([(kx - 3, 11), (kx + 3, 11)], fill=rgb("#aab4c6"))
    return edged(im, "#101622")


def button(hot):
    """The button on the card (its word is written over it)."""
    im = Image.new("RGBA", (104, 26), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle([1, 1, 102, 24], 11, fill=(254, 214, 225, 110 if hot else 70), outline=(224, 230, 242, 230 if hot else 150))
    d.line([(12, 3), (91, 3)], fill=(255, 255, 255, 90 if hot else 50))
    return im


CHIP = 48


def chip(who, lit):
    """Who runs, on the title card once there is a choice: her head on a plate, lit if she is the one chosen (dim if not)."""
    use(who)
    face = picture(POSES[0]).crop((2, 4, 46, 47))
    use("peek")
    im = Image.new("RGBA", (CHIP, CHIP), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle([0, 0, CHIP - 1, CHIP - 1], 10, fill=(254, 214, 225, 96 if lit else 26), outline=(224, 230, 242, 240 if lit else 70))
    if lit:
        d.line([(10, 2), (CHIP - 11, 2)], fill=(255, 255, 255, 90))
    else:
        face.putalpha(face.getchannel("A").point(lambda a: a * 0.5))
    im.alpha_composite(face, (2, 3))
    return im


#  What grows on the ground: a row for each land, five things across (a tuft, a bloom, a lump, the land's own thing, a fern), two pictures of each.
DECO = 24
TUFT = ["#4db37d", "#d8f0ff", "#c9a05a", "#ff9a3a", "#35e8ff", "#8f7f5e"]
STALK = ["#45a070", "#a9d4f0", "#9a8a4a", "#cfc4d6", "#8a93a3", "#d8cfb8"]
BLOOM = ["#ff8fb8", "#eaf6ff", "#ff9a4a", "#5ef0dc", "#ff2bd6", "#e9dfc6"]
EYE = ["#f08a2e", "#7ec8f0", "#ffe08a", "#e8fffb", "#ffffff", "#2a1e18"]
LUMP = ["#9aa0aa", "#ffffff", "#d9a066", "#54434c", "#3d4760", "#ddd3ba"]
FERN = [("#57ca8d", "#4db37d"), ("#8a7a70", "#8a7a70"), ("#9a8a4a", "#9a8a4a"), ("#ff7ad0", "#ffa0e0"), ("#35e8ff", "#ff2bd6"), ("#6e5c48", "#6e5c48")]


def deco(land, kind, step):
    im = Image.new("RGBA", (DECO, DECO), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    m, foot = 12, 23
    sway = step if land in (0, 2, 5) else 0
    line = None
    if kind == 0:
        col = TUFT[land]
        for n, (dx, tall) in enumerate(((-4, 8), (0, 12), (4, 9))):
            tip = (m + dx * 1.6 + sway, foot - tall)
            d.line([(m + dx // 2, foot), tip], fill=rgb(col), width=2)
            if land in (1, 3, 4):
                d.point([tip], fill=rgb("white" if step == 0 or land == 1 else col))
        line = shade(col, -0.55)
    elif kind == 1:
        #  (in the meadow its two pictures are two colours of flower; in the cave and the city it is lit, and flickers)
        col = "#ffe08a" if land == 0 and step else BLOOM[land]
        top = (m + 1, foot - 13)
        if land in (3, 4):
            d.ellipse([top[0] - 7, top[1] - 7, top[0] + 7, top[1] + 7], fill=rgb(col)[:3] + (40 if step else 70,))
        d.line([(m, foot), top], fill=rgb(STALK[land]))
        d.point([(m - 1, foot - 5), (m + 2, foot - 8)], fill=rgb(STALK[land]))
        for n in range(5):
            a = math.radians(n * 72 - 90)
            x, y = top[0] + round(3 * math.cos(a)), top[1] + round(3 * math.sin(a))
            d.rectangle([x - 1, y - 1, x + 1, y + 1], fill=rgb(col))
        d.rectangle([top[0] - 1, top[1] - 1, top[0], top[1]], fill=rgb(EYE[land]))
    elif kind == 2:
        col = LUMP[land]
        w, h = ((11, 8), (8, 6))[step]
        d.chord([m - w, foot - h, m + w, foot + h], 180, 360, fill=rgb(col))
        d.chord([m - w + 5, foot - h + 3, m + w, foot + h], 200, 360, fill=rgb(shade(col, -0.14)))
        d.line([(m - w + 4, foot - h + 2), (m - 1, foot - h + 1)], fill=rgb(shade(col, 0.5)))
        d.point([(m + 3, foot - 2), (m - 4, foot - 3)], fill=rgb(shade(col, -0.3)))
        line = shade(col, -0.5)
    elif kind == 3 and land == 0:
        #  a toadstool: a pale stem, a red cap with spots (two sizes of it)
        tall = 9 - 2 * step
        d.rectangle([m - 1, foot - tall, m + 1, foot], fill=rgb("#f6ead6"))
        d.chord([m - 7 + step, foot - tall - 6, m + 7 - step, foot - tall + 6], 180, 360, fill=rgb("#e2483c"))
        d.point([(m - 3, foot - tall - 2), (m + 2, foot - tall - 3), (m + 4, foot - tall - 1), (m - 1, foot - tall - 5)], fill=rgb("white"))
        line = "#6a1f1a"
    elif kind == 3 and land in (1, 3, 5):
        #  spikes: of ice; of rock with a hot tip; of bone
        col = ("", "#cfeaff", "", "#4a3640", "", "#e9dfc6")[land]
        for dx, tall in ((-5, 10), (0, 16), (5, 8)):
            d.polygon([(m + dx - 3, foot), (m + dx + dx // 5, foot - tall), (m + dx + 3, foot)], fill=rgb(col))
            d.line([(m + dx - 2, foot), (m + dx + dx // 5, foot - tall)], fill=rgb(shade(col, 0.15 if land == 3 else 0.6)))
            if land == 3:
                d.point([(m + dx + dx // 5, foot - tall)], fill=rgb("#fff2a0" if step else "#ff9a3a"))
        line = shade(col, -0.5)
    elif kind == 3 and land == 2:
        #  a dry bush
        for n in range(7):
            a = math.radians(200 + n * 23)
            end = (m + 10 * math.cos(a), foot + 11 * math.sin(a))
            d.line([(m, foot), end], fill=rgb("#8a6a3a"))
            a2 = a + 0.25 + 0.1 * step
            d.line([(m + 6 * math.cos(a), foot + 6 * math.sin(a)), (m + 10 * math.cos(a2), foot + 10 * math.sin(a2))], fill=rgb("#a8854a"))
    elif kind == 3:
        #  in the city, a small sign on a post, lit (two colours of it)
        nc = ("#35e8ff", "#ff2bd6")[step]
        d.line([(m, foot), (m, foot - 8)], fill=rgb("#8a93a3"))
        d.rectangle([m - 8, foot - 17, m + 8, foot - 8], fill=rgb("#10131f"), outline=rgb(nc))
        d.line([(m - 5, foot - 14), (m + 5, foot - 14)], fill=rgb(nc))
        d.line([(m - 5, foot - 11), (m + 1, foot - 11)], fill=rgb("white"))
    else:
        #  a fern, its fronds bowing (a bare twig in the snow; a thorn; a crystal that glows)
        if land == 3:
            d.ellipse([m - 9, foot - 14, m + 9, foot + 4], fill=rgb("#ff7ad0")[:3] + (30 if step else 50,))
        reach = (1.0, 0.8, 0.7, 0.75, 0.9, 0.7)[land]
        for n in (0, 4, 1, 3, 2):
            lean = (n - 2) / 2
            l = (15 - 2.5 * abs(n - 2)) * reach
            mid = (m + lean * 3 + sway * lean, foot - l * 0.7)
            end = (m + lean * l * 0.75 + sway * (1 if lean else 0), foot - l * (1 - 0.45 * abs(lean)))
            d.line([(m, foot), mid, end], fill=rgb(FERN[land][n % 2]), width=3 if land == 3 else 2 if land == 0 else 1)
    return edged(im, line) if line else im

#  What a finger presses, where there are no keys: left, right, jump and bite, each as it is and pressed; and three small ones (a pause,
#  the sound on, the sound off).
TPAD = 60


def pad(kind, down):
    im = Image.new("RGBA", (TPAD, TPAD), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.ellipse([1, 1, TPAD - 2, TPAD - 2], fill=(254, 214, 225, 120) if down else (16, 22, 34, 120), outline=(224, 230, 242, 235 if down else 170))
    d.arc([5, 5, TPAD - 6, TPAD - 6], 200, 340, fill=(255, 255, 255, 110 if down else 60))
    ink = (255, 255, 255, 255 if down else 215)
    c = TPAD // 2
    if kind in ("left", "right"):
        s = -1 if kind == "left" else 1
        d.polygon([(c + s * 13, c), (c - s * 7, c - 14), (c - s * 7, c + 14)], fill=ink)
    elif kind == "jump":
        d.polygon([(c, c - 16), (c - 15, c), (c - 6, c), (c - 6, c + 14), (c + 5, c + 14), (c + 5, c), (c + 14, c)], fill=ink)
    else:
        #  a shark's jaws: two rows of teeth
        for i in range(4):
            x = c - 16 + i * 8
            d.polygon([(x, c - 12), (x + 7, c - 12), (x + 3, c - 2), (x + 4, c - 2)], fill=ink)
            d.polygon([(x + 4, c + 12), (x + 11, c + 12), (x + 7, c + 2), (x + 8, c + 2)], fill=ink)
        d.line([(c - 17, c - 13), (c + 16, c - 13)], fill=ink, width=2)
        d.line([(c - 13, c + 13), (c + 20, c + 13)], fill=ink, width=2)
    return im


def pad_small(kind):
    im = Image.new("RGBA", (28, 28), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.ellipse([1, 1, 26, 26], fill=(16, 22, 34, 120), outline=(224, 230, 242, 170))
    ink = (255, 255, 255, 225)
    if kind == "pause":
        d.rectangle([9, 8, 11, 19], fill=ink)
        d.rectangle([16, 8, 18, 19], fill=ink)
    else:
        d.ellipse([8, 15, 13, 19], fill=ink)
        d.line([(13, 17), (13, 7)], fill=ink)
        d.line([(13, 7), (18, 9), (18, 12)], fill=ink)
        if kind == "quiet":
            d.line([(7, 21), (20, 6)], fill=(255, 92, 138, 255), width=2)
    return im


def main():
    where = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.abspath(__file__))
    rows = CH * len(ROWS) * 2
    bites = BH * ((len(BITE) + 1) // 2)
    top = rows + bites + FH * len(FISH)       # where the critters start
    sheet = Image.new("RGBA", (CW * 5, top + LANDS * (BUN[1] + VAC[1] + CUC[1]) + 3 * ITEM + 3 * POOL[1] + ICE[1] + 28 + 22 + 56 + 16 + 16 + 26 + LANDS * DECO + 2 * TPAD + 28), (0, 0, 0, 0))
    for f, (face, shark) in enumerate(ROWS):
        for i, pose in enumerate(POSES):
            img = picture(pose, face, shark)
            sheet.paste(img, (i * CW, f * CH))
            sheet.paste(img.transpose(Image.FLIP_LEFT_RIGHT), (i * CW, (f + len(ROWS)) * CH))
    for i, gape in enumerate(BITE):
        sheet.paste(bite(gape), (i % 2 * BW, rows + i // 2 * BH))
    for r, colours in enumerate(FISH):
        for i, (wide, wag) in enumerate(FISH_POSES):
            sheet.paste(fish(*colours, wide, wag), (i * FW, rows + bites + r * FH))
    for size, draw in ((BUN, bunny), (VAC, vacuum), (CUC, cucumber)):
        for land in range(LANDS):
            for i in range(3):
                img = flat(draw(land, 0)) if i == 2 else draw(land, i)
                sheet.paste(img, (i * size[0], top + land * size[1]))
        top += LANDS * size[1]
    for r, (kind, tint) in enumerate(ITEMS):
        for i in range(2):
            sheet.paste(item(kind, tint, i), (i * ITEM, top + r * ITEM))
    top += 3 * ITEM
    for r, col in enumerate(POOLS):
        for i in range(4):
            sheet.paste(pool(col, i), (i * POOL[0], top + r * POOL[1]))
    top += 3 * POOL[1]
    for i in range(8):
        sheet.paste(icicle(i % 4, i >= 4), (i * ICE[0], top))
    top += ICE[1]
    for i in range(2):
        sheet.paste(sprinkler(i == 1), (i * 24, top))
        sheet.paste(jet(True, i), (48 + i * 24, top))
        sheet.paste(jet(False, i), (96 + i * 16, top))
    top += 28
    for i in range(3):
        sheet.paste(cushion(i), (i * 48, top))
    for i in range(2):
        sheet.paste(arrows(i), (150 + i * 14, top))
    top += 22
    for i, col in enumerate(("#4fb07a", "#a39880")):
        sheet.paste(cactus(col), (i * 32, top))
    top += 56
    for i, full in enumerate((13, 0, 3, 6, 9, 11)):
        sheet.paste(heart(full), (i * 18, top))
    for i, kind in enumerate(("nip", "star", "shark", "note")):
        sheet.paste(small(kind), (108 + i * 16, top))
    for row, turn in enumerate((0, 36)):
        for i, (col, r) in enumerate((("#ffd84a", 6.5), ("#ffffff", 6.5), ("#ffd84a", 3.5), ("#ffffff", 3.5))):
            sheet.paste(burst_star(col, r, turn), (172 + i * 16, top + row * 16))
    top += 16
    for i in range(3):
        sheet.paste(switch(i), (i * 28, top))
    top += 16
    for i in range(2):
        sheet.paste(button(i == 1), (i * 104, top))
    top += 26
    for land in range(LANDS):
        for kind in range(5):
            for i in range(2):
                sheet.paste(deco(land, kind, i), ((kind * 2 + i) * DECO, top + land * DECO))
    top += LANDS * DECO
    for i, kind in enumerate(("left", "right", "jump", "bite")):
        for row in range(2):
            sheet.paste(pad(kind, row == 1), (i * TPAD, top + row * TPAD))
    for i, kind in enumerate(("pause", "sound", "quiet")):
        sheet.paste(pad_small(kind), (i * 28, top + 2 * TPAD))
    print("the pads are at", top)
    #  the world (make_world.py), to the right of all that: the sheet is 2048 across, and src/atlas.rs says where each picture of it is
    #  (and no taller than it is wide: a sheet over 4096 either way is more than some phones' graphics will take)
    import make_world
    pictures = make_world.everything()
    #  (her swing: three pictures for each face, facing right)
    pictures["P_SWING"] = [picture(pose, face, shark) for face, shark in ROWS for pose in SWING]
    #  Akane, as Peek is in her own rows and her swing: five poses for each face, facing right (the game turns them round), and her swing
    use("oni")
    pictures["A_BODY"] = [picture(pose, face, shark) for face, shark in ROWS for pose in POSES]
    pictures["A_SWING"] = [picture(pose, face, shark) for face, shark in ROWS for pose in SWING]
    use("peek")
    #  and the two of them to choose from: Peek dim and lit, Akane dim and lit
    #  her sword, as the bone is: sixteen pictures of it, turned; in a bubble to pick up, in place of the shark; and small, beside how long it lasts
    pictures["A_BLADE"] = [katana(t * 22.5) for t in range(16)]
    pictures["A_ITEM"] = [item("katana", "#ff3b4a", i) for i in range(2)]
    pictures["A_SMALL"] = [katana(45, 16, 0.3, 19)]
    #  an oni's mask in a bubble, in place of the catnip; and small, beside how long it lasts
    pictures["A_MASK"] = [item("mask", "#ff3b4a", i) for i in range(2)]
    pictures["A_MASK_S"] = [mask(small=True)]
    #  the winged boots in a bubble; small, beside how long they last; and the wings at her own ankles while she has them
    pictures["I_BOOTS"] = [item("boots", "#b48cff", i) for i in range(2)]
    pictures["I_BOOTS_S"] = [boots_small()]
    pictures["I_WING"] = [wing(up, True) for up in (True, False)]
    #  (and as she wears the one she picks up, across her back: bigger, its point down and a little forward)
    pictures["A_BIG"] = [katana(152, 164, 1.25)]
    #  what she gathers in place of fish: four pictures of a red flame, then four of the rare blue one
    pictures["A_FLAME"] = [flame(gold, i) for gold in (False, True) for i in range(4)]
    #  the newer critters (a row for each land: two of it going, one of it flat), and the newer things in the way
    #  (the desert's bats and the wasteland's are vultures: bigger pictures, in the same places of the list)
    flier = lambda land: vulture if land in (2, 5) else bat
    pictures["C_BAT"] = [flier(land)(land, i) if i < 2 else flat(flier(land)(land, 1), 1.0 if land in (2, 5) else 1.1, 0.35) for land in range(LANDS) for i in range(3)]
    pictures["C_LLAMA"] = [llama(land, i) if i < 3 else flat(llama(land, 0), 1.0, 0.3) for land in range(LANDS) for i in range(4)]   # (four of it: two chewing, one about to spit, one flat)
    pictures["C_BURR"] = [burr(land, i) if i < 2 else flat(burr(land, 0)) for land in range(LANDS) for i in range(3)]
    pictures["H_FALL"] = [faller(land) for land in range(LANDS)]
    pictures["H_LEAP"] = [leaper(col, i % 2, i >= 2) for col in POOLS for i in range(4)]
    pictures["H_CRACK"] = [cracks(i) for i in range(2)]
    pictures["H_DROP"] = [drop(i) for i in range(4)]
    pictures["WHO_CHIP"] = [chip(who, lit) for who in ("peek", "oni") for lit in (False, True)]
    consts = dict(__import__("make_dragon").CONSTS)
    consts["P_SWING_HAND"] = [swing_hand(pose) for pose in SWING]
    consts["P_SWING_BONE"] = [(pose["bone"], 0) for pose in SWING]
    spots, deep = make_world.pack(pictures, 256, 1792)
    whole = Image.new("RGBA", (2048, max(sheet.height, deep)), (0, 0, 0, 0))
    whole.paste(sheet, (0, 0))
    for name, ims in pictures.items():
        for im, (x, y, w, h) in zip(ims, spots[name]):
            whole.paste(im, (x, y))
    sheet = whole
    lines = ["//! Where each picture of the world is in peek.png: its left, top, width and height. Written by assets/make_sprites.py; not to be edited.", "",
             "pub const SHEET_W: f32 = %d.0;" % sheet.width, "pub const SHEET_H: f32 = %d.0;" % sheet.height]
    for name, rects in spots.items():
        lines.append("pub const %s: [[f32; 4]; %d] = [%s];" % (name, len(rects), ", ".join("[%d.0, %d.0, %d.0, %d.0]" % r for r in rects)))
    #  (and the dragon's own numbers: where its pieces go)
    for name, pairs in consts.items():
        lines.append("pub const %s: [[f32; 2]; %d] = [%s];" % (name, len(pairs), ", ".join("[%d.0, %d.0]" % tuple(p) for p in pairs)))
    src = os.path.join(where, "..", "src") if os.path.isdir(os.path.join(where, "..", "src")) else where
    with open(os.path.join(src, "atlas.rs"), "w") as f:
        f.write("\n".join(lines) + "\n")
    print("the sheet is", sheet.size)
    sheet = sheet.resize((sheet.width * SCALE, sheet.height * SCALE), Image.NEAREST)
    out = os.path.join(where, "peek.png")
    sheet.save(out)
    print(out, sheet.size)
    icon(where)


def icon(where):
    """peekrun.svg, the program's icon: Peek standing on a strip of grass under a blue sky, a fish beside her. Each pixel a square."""
    img = picture(POSES[0])
    q, ox, oy = 3.25, 30, 5
    rects = []
    for y in range(CH):
        x = 0
        while x < CW:
            px = img.getpixel((x, y))
            if px[3] == 0:
                x += 1
                continue
            run = 1
            while x + run < CW and img.getpixel((x + run, y)) == px:
                run += 1
            rects.append('<rect x="%g" y="%g" width="%g" height="%g" fill="#%02x%02x%02x"/>' % (ox + x * q, oy + y * q, run * q + 0.05, q + 0.05, px[0], px[1], px[2]))
            x += run
    svg = """<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256">
  <title>Peek Run</title>
  <!-- Peek Run: Peek (the game's pixel-art cat girl, drawn by make_sprites.py) on a strip of grass, a fish to eat beside her. -->
  <defs>
    <linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#6aa9e9"/><stop offset="1" stop-color="#c4e4fb"/></linearGradient>
    <clipPath id="in"><rect x="12" y="12" width="232" height="232" rx="52"/></clipPath>
  </defs>
  <rect x="12" y="12" width="232" height="232" rx="52" fill="url(#sky)"/>
  <g clip-path="url(#in)">
    <ellipse cx="196" cy="70" rx="30" ry="12" fill="#ffffff" opacity="0.9"/><circle cx="186" cy="60" r="13" fill="#ffffff" opacity="0.9"/><circle cx="204" cy="58" r="15" fill="#ffffff" opacity="0.9"/>
    <rect x="12" y="218" width="232" height="30" fill="#a8642a"/><rect x="12" y="212" width="232" height="12" rx="4" fill="#4caf50"/>
    <g shape-rendering="crispEdges">%s</g>
    <g transform="translate(206 150)"><path d="M10 0 L30 -14 L24 0 L30 14 Z" fill="#f08a2e" stroke="#2a1b33" stroke-width="3" stroke-linejoin="round"/><ellipse cx="0" cy="0" rx="20" ry="13" fill="#f08a2e" stroke="#2a1b33" stroke-width="3"/><circle cx="-9" cy="-3" r="2.6" fill="#1a1a1a"/></g>
  </g>
  <rect x="12" y="12" width="232" height="232" rx="52" fill="none" stroke="#ffffff" stroke-opacity="0.55" stroke-width="4"/>
</svg>
""" % "".join(rects)
    out = os.path.join(where, "peekrun.svg")
    with open(out, "w") as f:
        f.write(svg)
    print(out)


if __name__ == "__main__":
    main()
