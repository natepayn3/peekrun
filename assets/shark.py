"""The shark's bite (Peek's, once she has the shark's hood up): it bursts out of a splash ahead of her, opens wide, snaps shut, chews and dives
back. Every picture of it is drawn whole, with the pen she is drawn with (inkpen.py)."""
import math
import sys
from PIL import Image
from inkpen import Pen, SS

W, H, AT = 152, 120, (30, 66)               # (AT: where the middle of the splash is in each picture)
SIZE = 0.85                                 # (beside her: its eye is put by hand, and stays as big as it is)
B = dict(b="#6f9cc4", h="#a6d0ea", s="#4c719f", l="#1f3260")                          # its back: her hoodie's blue
P = dict(b="#f4f9ff", s="#c3d6ee", l="#4a628f")                                      # its belly
G = dict(b="#ff8fae", s="#d94f7f", l="#7a1f48")                                      # its gums, its tongue
WA = dict(b="#62c4ee", h="#e6faff", s="#2f86c6", l="#1c4c8c")                        # the water

#  eyes, by hand: hungry, wide, and shut for joy on what it has caught
INK = {"K": "#141a3a", "W": "#ffffff", "c": "#58c8f0", "n": "#27407c", "b": "#ff9db4"}
EYE = {
    "keen": ["KKK........", "KKKKKK.....", ".KKKKKKKK..", "..KWWnKKKKK", "..KWWnnKKK.", "..KKnnnWK..", "..KKcccKK..", "...KcccK...", "....KKK...."],
    "wide": ["KK.........", "KKKKK......", "..KKKKKKK..", "..KKKKKKKKK", ".KKWWWnnKK.", ".KWWWWnnnK.", ".KWWWnnnnK.", ".KKWnnncWK.", ".KKnccccKK.", "..KKcccKK..", "...KKKKK..."],
    "joy": ["....KKK....", "..KKKKKKK..", ".KKK...KKK.", "KKK.....KKK", "KK.......KK"],
}

#  each: how far out of the splash it is, how wide its jaws are, its eye, how big the splash is, how it is squashed (long, tall), what flies
FRAMES = [
    dict(out=-46, gape=0, eye="keen", splash=0.6),
    dict(out=-22, gape=16, eye="keen", splash=1.0),
    dict(out=-6, gape=44, eye="wide", splash=1.12, squash=(1.05, 0.97)),
    dict(out=0, gape=66, eye="wide", splash=1.0, squash=(0.98, 1.04)),
    dict(out=2, gape=60, eye="wide", splash=0.9, tongue=2),
    dict(out=7, gape=20, eye="keen", splash=0.84, squash=(1.06, 0.95)),
    dict(out=8, gape=0, eye="joy", splash=0.8, squash=(1.08, 0.9), snap=1),
    dict(out=5, gape=0, eye="joy", splash=0.8, squash=(0.96, 1.05), snap=2),
    dict(out=4, gape=7, eye="joy", splash=0.8, puff=1),
    dict(out=-26, gape=0, eye="keen", splash=0.95),
    dict(out=None, splash=0.8, drops=1),
]


def smooth(t):
    t = max(0.0, min(1.0, t))
    return t * t * (3 - 2 * t)


def spin(x, y, deg):
    s, c = math.sin(math.radians(deg)), math.cos(math.radians(deg))
    return x * c - y * s, x * s + y * c


def tooth(p, x, y, w, h, lean=0):
    p.shape([(x - w, y, 1), (x + lean, y + h, 1), (x + w, y, 1)], "#ffffff", P["l"], shade=[([(x + 0.2, y, 1), (x + lean, y + h, 1), (x + w, y, 1)], "#cfdcf4")], width=0.8)


def ring(p, k, front):
    """The splash it comes through: a hoop of water seen from the side, foam round it; the near half of it is in front of the shark."""
    rx, ry = 11 * k, 33 * k
    el = lambda a, q=1.0: (rx * q * math.cos(math.radians(a)), ry * q * math.sin(math.radians(a)))
    if not front:
        p.shape([el(a) for a in range(0, 360, 30)], WA["s"], WA["l"], shade=[([el(a, 0.74) for a in range(0, 360, 30)], "#1d3f7c")])
        #  (tongues of water thrown up and down off its far side)
        for a, r in ((68, 15), (94, 19), (-70, 13), (-96, 15)):
            x, y = el(a)
            dx = -7 if abs(a) > 90 else 6
            p.shape([(x - 4 * k, y * 0.9, 1), (x + dx * k, y + math.copysign(r * k, y), 1), (x + 4 * k, y * 0.9, 1)], WA["b"], WA["l"])
        return
    #  the near half: a crescent of bright water with a crest of foam
    pts = [el(a, 1.04) for a in range(90, 271, 20)] + [el(a, 0.62) for a in range(262, 97, -20)]
    p.shape(pts, WA["b"], WA["l"], shade=[([el(a, 0.98) for a in range(100, 261, 20)] + [el(a, 0.82) for a in range(258, 101, -20)], WA["h"])])
    for a, r in ((104, 5.2), (134, 4.2), (163, 5.0), (194, 4.2), (222, 5.0), (252, 4.6)):
        x, y = el(a, 1.02)
        p.dot(x, y, r * k, WA["h"], WA["l"], width=0.9)
        p.dot(x + 0.8, y - 1.2, r * k * 0.5, WA["b"])


def drops(p, k, seed, far=1.0):
    for i in range(9):
        a = 40 + (i * 77 + seed * 31) % 280
        r = (30 + (i * 13 + seed * 7) % 13) * k * far
        x, y = r * 0.62 * math.cos(math.radians(a)), r * math.sin(math.radians(a))
        p.dot(x, y, 1.3 + (i % 3) * 0.5, WA["h"] if i % 2 else WA["b"], WA["l"], width=0.8)


def body(p, q):
    out, gape = q["out"], q["gape"]
    sx, sy = q.get("squash", (1, 1))
    up, lo = gape * 0.46, -gape * 0.54
    puff = q.get("puff", 0)
    HX = 36                                                  # the hinge of its jaws, from the splash, when it is all the way out
    put = lambda x, y: (out + HX + x * sx, y * sy)

    def top(x, y):                                           # its head goes up as it opens, bending from its shoulders
        rx, ry = spin(x, y, up * smooth((x + 26) / 26))
        return put(rx, ry)

    def low(x, y):
        rx, ry = spin(x, y, lo)
        return put(rx, ry)
    trunk = lambda x, y: put(x, y)
    c = p.c
    c.save()
    #  (nothing of it is seen behind the splash)
    c.rectangle(0, -100, 200, 200)
    c.clip()
    #  the far fin, under it
    p.f = trunk
    p.shape([(-20, -10), (-25, -24), (-34, -31, 1), (-34, -20), (-31, -8)], B["s"], B["l"])
    #  (between its jaws there is nothing: what is behind it is seen through them, as with the dragon)
    #  its lower jaw: the chin, the gum along it, the tongue, the teeth
    p.f = low
    p.shape([(-12, -2), (0, 0), (14, -1), (28, -1), (36.4, 1.4), (38.4, -3), (34, -9.6), (24, -14.4), (8, -17.4), (-8, -18), (-16, -12)], P["b"], P["l"], shade=[([(-16, -10), (4, -11.4), (22, -9.6), (33, -5.6), (40, -2), (36, -14), (10, -22), (-16, -22)], P["s"])])
    if gape > 3:
        t = q.get("tongue", 0)
        p.shape([(0, -1), (8, 4.6), (18, 5.4 + t), (27, 3 + t), (30, -0.4), (18, -2.6)], G["b"], G["l"], shade=[([(4, 0), (16, 1.4), (29, 0.6), (26, -4), (4, -4)], G["s"])])
        p.shape([(-1, 0.6), (14, 0.8), (28, 0.8), (36.4, 3, 1), (36.6, -1.8), (28, -3.4), (14, -3.6), (0, -2.6)], G["b"], G["l"], width=0.9)
        for x, h in ((8, 5), (15, 6), (22, 6), (28.6, 6), (34.4, 5.4)):
            tooth(p, x, 0.2 if x < 30 else 1.4, 2.7, h, -0.8)
    #  its head and back, all one; pale from under its eye down
    p.f = top
    shape = [(-62, 17), (-44, 21), (-26, 25.6), (-8, 28), (10, 27), (24, 22.6), (35, 15.6), (43, 8.4), (45, 3.4), (41.6, -0.6), (32, 0.4), (16, 1), (3, 0, 1), (-2, -9 - puff * 2), (-12, -17 - puff * 2), (-28, -19), (-46, -17), (-62, -14)]
    p.shape(shape, B["b"], B["l"], shade=[
        ([(-64, -1), (-40, -3), (-18, -1.6), (0, 4), (14, 6.6), (30, 5.4), (47, 5), (46, -4), (0, -30), (-64, -30)], P["b"]),
        ([(-64, -12), (-40, -14.6), (-20, -14), (-8, -8), (0, -2), (6, -30), (-64, -30)], P["s"]),
        ([(-64, 7), (-40, 6), (-22, 7), (-4, 11), (8, 11.4), (0, 4.4), (-18, -1.4), (-40, -3), (-64, -1)], B["s"]),
        ([(-40, 19.6), (-24, 23.4), (-6, 25.6), (10, 24.6), (22, 20.6), (19, 19), (6, 21.8), (-8, 22.4), (-26, 20)], B["h"])])
    #  (its freckles, a nostril, its gills)
    for x, y in ((37, 10.6), (33, 13), (2, 19.6), (-3, 17), (-1, 22.4)):
        p.dot(x, y, 0.8, B["s"])
    p.line([(39.6, 7.4), (41.4, 6)], B["l"], 1.2)
    for i in range(3):
        p.line([(-9 - i * 5, 10 - i * 0.6), (-11.4 - i * 5, 4), (-9.6 - i * 5, -2.4)], B["l"], 1.1)
    if gape > 3:
        p.shape([(2, 1.4), (16, 3.4), (32, 3), (43.4, 2.8, 1), (41, -1.4), (30, -1.2), (16, -0.8), (3, -1.4)], G["b"], G["l"], width=0.9)
        for x, h in ((7, 5), (13.6, 6.4), (20.6, 7), (27.6, 7), (34.4, 7), (40, 5.6)):
            tooth(p, x, 0, 3.0, -h, -0.8)
    else:
        #  shut: a grin all along it, the teeth meeting in it, and its cheek pushed up at the end
        p.line([(-1.6, 5.6), (1, 1.4), (12, -0.6), (26, -1), (40, 0.6)], G["l"], 1.5)
        for i, x in enumerate((7, 13, 19, 25, 31, 36.6)):
            tooth(p, x, -0.4, 2.7, -5.4, -0.4)
    #  the fin on its back, a bite out of the edge of it; the near fin at its side
    p.shape([(-6, 27), (-13, 37), (-26, 47, 1), (-25.4, 40), (-22.4, 36.4, 1), (-25.4, 33.4), (-26, 24)], B["b"], B["l"], shade=[([(-27, 22), (-26, 48), (-20, 40), (-17, 32), (-14, 24)], B["s"])])
    p.f = trunk
    p.shape([(-12, -8), (-15, -19), (-26, -30, 1), (-29, -20), (-26, -9), (-19, -5.4)], B["b"], B["l"], shade=[([(-30, -8), (-27, -31), (-21, -20), (-20, -8)], B["s"])])
    p.f = top
    c.restore()
    #  its eye, and a blush under it
    e = (16.5, 14)
    if top(*e)[0] > 9:
        p.stamp(*e, EYE[q["eye"]], INK)
        if top(5, 7)[0] > 6:
            p.stamp(8.4, 7.4, ["bbbb", "bbbb"] if q["eye"] == "joy" else ["bbb"], INK)
    p.f = lambda x, y: (x, y)
    return top(44, 1)


def draw(q):
    p = Pen(W, H, AT)
    p.c.scale(SIZE, SIZE)
    k = q["splash"]
    ring(p, k, False)
    tip = body(p, q) if q["out"] is not None else None
    ring(p, k, True)
    drops(p, k, FRAMES.index(q), 1.25 if q.get("drops") else 1.0)
    n = q.get("snap")
    if n:
        #  shut on something: a star of light off its teeth
        x, y = tip[0] + 5, tip[1] - 1
        for i in range(9):
            a = -108 + i * 27
            r0, r1 = (6, 15 + 5 * (i % 2)) if n == 1 else (14, 20 + 4 * (i % 2))
            (ca, sa) = math.cos(math.radians(a)), math.sin(math.radians(a))
            w = 2.6 if n == 1 else 1.5
            p.shape([(x + r0 * ca - w * sa, y + r0 * sa + w * ca, 1), (x + r1 * ca, y + r1 * sa, 1), (x + r0 * ca + w * sa, y + r0 * sa - w * ca, 1)], "#fff3b0" if i % 2 else "#ffffff", "#c8741c", width=0.8)
    return p.done("#141a3a")


def everything():
    """The pictures, each trimmed, and where the middle of the splash is in each."""
    pics, at = [], []
    for q in FRAMES:
        im = draw(q)
        x0, y0, x1, y1 = im.getbbox()
        pics.append(im.crop((x0, y0, x1, y1)))
        at.append((AT[0] - x0, AT[1] - y0))
    return pics, at


if __name__ == "__main__":
    z = int(sys.argv[2]) if len(sys.argv) > 2 else 3
    sheet = Image.new("RGBA", (W * 4, H * 3), (96, 150, 120, 255))
    for i, q in enumerate(FRAMES):
        sheet.alpha_composite(draw(q), (i % 4 * W, i // 4 * H))
    sheet.resize((sheet.width * z, sheet.height * z), 0).save(sys.argv[1])
