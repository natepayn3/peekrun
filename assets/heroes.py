"""Peek and Akane, big-headed and small-bodied, after their paintings on the title: every pose of them drawn whole (inkpen.py)."""
import math
import sys
from pathlib import Path
from PIL import Image
from inkpen import Pen, lerp

W, H, FOOT = 144, 136, (74, 98)

SK = dict(b="#ffe9de", s="#f7b9b6", l="#93405a")                                     # skin
HA = dict(b="#ff9cbd", h="#ffc9da", s="#e0689b", d="#b8447e", l="#7a2558")           # Peek's hair
HO = dict(b="#6f9cc4", h="#9cc6e2", s="#4c719f", l="#253a66")                        # her shark hoodie
NV = dict(b="#4a55a0", h="#6c7bcc", s="#343a78", l="#20204c")                        # navy
WH = dict(b="#ffffff", s="#cdd4ee", l="#5f6494")
RD = dict(b="#f0324e", h="#ff8078", s="#b3183f", l="#6b0f34")
SI = dict(b="#e6eaf8", h="#ffffff", s="#adb6dc", d="#7f88ba", l="#43467a")           # Akane's hair
BK = dict(b="#3b3d5c", h="#6a70a0", s="#272739", l="#131022")                        # her black

EYE = {"K": "#3b1030", "k": "#7a2146", "D": "#9c1238", "R": "#e8284a", "P": "#ff8a92", "W": "#ffffff", "e": "#dfe0f4", "b": "#ff9d9f", "S": "#f7b9b6", "f": "#ffe9de", "m": "#93405a", "t": "#ffffff", "o": "#c2355a"}


def turn(at, deg, to):
    """Points of a thing's own, turned about its middle and put at `to`."""
    s, c = math.sin(math.radians(deg)), math.cos(math.radians(deg))
    return lambda x, y: (to[0] + (x - at[0]) * c - (y - at[1]) * s, to[1] + (x - at[0]) * s + (y - at[1]) * c)


# ── faces: near eye, far eye, mouth, by hand ──
NEAR = {
    "open": ["...KKKKKK.", ".KKKKKKKKK", "KKKDDDDDKK", "K.WDDDDDDK", "..WDWWDDD.", "..eDWWKDR.", "..eDRKKRR.", "..eRRRRPR.", "..eRPPWPR.", "...RPPPP..", "....kkk..."],
    "stern": ["KK........", ".KKKK.....", "KKKKKKKK..", "KKDDDDKKKK", "..WDDDDDDK", "..WDWWDDD.", "..eDWWKRR.", "..eRRRRPR.", "..eRPPWPR.", "...RPPPP..", "....kkk..."],
    "shut": ["", "", "", "", "", "", "K........K", "KKK....KKK", "..KKKKKK..", "...K..K...", ""],
    "joy": ["", "", "", "", "...KKKK...", "..KKKKKK..", ".KKK..KKK.", "KKK....KKK", "KK......KK", "", ""],
    "hurt": ["", "", "", "KKK.......", ".KKKKK....", "....KKKKK.", "......KKKK", "....KKKK..", ".KKKKK....", "KKK.......", ""],
}
FAR = {
    "open": [".KKKKK.", "KKKKKKK", "KDDDDKK", "KDDDDDK", "DWWDDW.", "DWWKDW.", "RRKKRe.", "RRRPRe.", "RPWPRe.", ".PPPR..", "..kkk.."],
    "stern": [".....KK", "...KKK.", ".KKKKKK", "KKKDDDK", "KDDDDW.", "DWWDDW.", "DWWKRe.", "RRRPRe.", "RPWPRe.", ".PPPR..", "..kkk.."],
    "shut": ["", "", "", "", "", "", "K.....K", "KK...KK", ".KKKKK.", "", ""],
    "joy": ["", "", "", "", "..KKK..", ".KKKKK.", "KKK.KKK", "KK...KK", "", "", ""],
    "hurt": ["", "", "", "....KKK", "..KKKK.", "KKKK...", "KKK....", ".KKKK..", "...KKKK", ".....KK", ""],
}
MOUTH = {
    "smile": ["m...m", ".mmm."], "flat": [".mmm."], "cat": ["m..m..m", ".mm.mm."], "yell": ["mmmmm", "motom", "mooom", ".mmm."],
    "grin": ["mmmmmm", "mttttm", ".mmmm."], "ow": [".mmm.", "mooom", "mooom"], "joy": ["mmmmmm", "mooootm"[:6], ".mbbm.", "..mm.."],
}


def face(p, eyes, mouth, blush=True, look=0):
    if eyes == "arc":
        for x0, x1 in ((-8, 0), (7, 13)):
            p.line([(x0, -4), ((x0 + x1) / 2, -0.4), (x1, -4)], EYE["K"], 1.9)
        p.shape([(2, -8.4, 1), (7.4, -8.4, 1), (4.8, -12)], EYE["o"], EYE["m"])
        return
    p.stamp(-4.0 + look, -2.8, NEAR[eyes], EYE)
    p.stamp(10.6 + look, -2.8, FAR[eyes], EYE)
    if blush:
        p.stamp(-7 + look, -9.4, ["bbbb"], EYE)
        p.stamp(13 + look, -9.4, ["bbb"], EYE)
    p.stamp(4.6 + look, -11.0, MOUTH[mouth], EYE)


FACE = [(-12, 6), (-12, -3), (-8.5, -9.5), (-1, -13.5), (5, -14.6), (10.5, -12.6), (15, -7.5), (16, 0), (15, 9), (0, 14)]


def skull(tilt, at):
    """Her head's own points, put where it is: wider than it is tall."""
    t = turn((0, -14), tilt, at)
    return lambda x, y: t(x * 1.12, -14 + (y + 14) * 0.96)


def sway(p, base, dx, dy, top=6, reach=26):
    """The hair below `top` of the head blown (dx, dy), more the further down it is."""
    def f(x, y):
        t = max(0.0, min(1.4, (top - y) / reach))
        k = t * t * (3 - 2 * min(t, 1)) if t < 1 else t
        return base(x + dx * k, y + dy * k)
    return f


def ears(p, e, near):
    H_ = HA
    if near:
        p.shape([(-17.6, 10), (-21.4 - e * 0.3, 20), (-22 - e, 31.4 - abs(e) * 0.4, 1), (-13, 27.4), (-4.4, 20), (-9, 14)], H_["b"], H_["l"], shade=[([(-17, 12), (-20.4 - e, 28.4, 1), (-7.6, 20.6), (-10, 13)], "#ff7fa6"), ([(-22, 10), (-24, 24), (-21.8 - e, 32, 1), (-19.4, 20), (-16.6, 10)], H_["s"])])
        p.shape([(-16, 12), (-18.6, 20.4, 1), (-15.6, 18.8), (-15.4, 24.6, 1), (-12.4, 19.6), (-9.4, 21, 1), (-9, 13)], "#ffffff", shade=[([(-18, 12), (-17.4, 20), (-14.4, 16), (-9, 15.4), (-8, 12)], "#ffd9e2")])
    else:
        p.shape([(6, 18), (12 + e * 0.4, 25.4), (20.4 + e, 30.6 - abs(e) * 0.4, 1), (21, 21), (18, 10)], H_["b"], H_["l"], shade=[([(10.4, 18), (19 + e, 27.8, 1), (18, 12)], "#ff7fa6")])
        p.shape([(11, 16), (13, 21.6, 1), (15, 19.6), (17.2, 23.6, 1), (17.4, 13)], "#ffffff")


def peek_head(p, at, tilt=0, blow=(0, 0), eyes="open", mouth="smile", ear=0, hood=False, back=True, front=True):
    base = skull(tilt, at)                               # it turns about her chin
    hair = sway(p, base, *blow) if not hood else base
    H_ = HA
    if back:
        p.f = hair
        #  the back of her hair: a full bob, its ends flicking out in big points
        p.shape([(-14, 15), (-21, 5), (-22, -4), (-27.5, -12.5, 1), (-22.6, -11.4), (-24.5, -19.5, 1), (-17.4, -15.4), (-14.5, -21.5, 1), (-7, -16), (2, -14), (11, -15.5), (16.5, -19.5, 1), (18.2, -14), (25, -15.5, 1), (21.8, -7.4), (21.5, 3), (15, 15)], H_["s"], H_["l"],
                shade=[([(-12, 6), (-15, -8), (-13, -19), (4, -13), (16, -17), (18, -6), (12, 6)], H_["d"])])
    if not front:
        return
    p.f = base
    if not hood:
        ears(p, ear, False)
    p.shape(FACE, SK["b"], SK["l"], shade=[([(-13, 14), (-13, 1), (-9, 3.4), (-3, 5), (3, -1.6), (6, 5), (11, 5.6), (17, 2), (17, 14)], SK["s"])])
    face(p, eyes, mouth)
    p.f = hair
    #  the far lock, and the near one: long, in front of where her own ear would be, its end split
    p.shape([(12.6, 12), (15.4, 4), (14.6, -4), (16.4, -13.6, 1), (20, -7.4), (21, 1), (18, 11)], H_["b"], H_["l"], shade=[([(13, -3), (17.4, -3), (21, -8), (17, -15)], H_["s"]), ([(18.6, 8), (18.6, -4), (22, -4), (22, 8)], H_["s"])])
    p.shape([(-11, 14), (-18.6, 7), (-20.6, -2), (-20, -9), (-22.4, -17.5, 1), (-16.4, -13), (-14.4, -18.5, 1), (-11, -9.6), (-10.4, -1), (-8.6, 7)], H_["b"], H_["l"], shade=[([(-23, -4), (-18.4, -2), (-17, -9), (-12.6, -12), (-9, -20), (-24, -20)], H_["s"]), ([(-10.4, 6), (-13, -1), (-13, -9), (-9, -9), (-8, 6)], H_["s"])])
    p.f = base
    #  the top of her head and her fringe, parted a little to one side: three big pieces, the point of the middle one between her eyes
    p.shape([(-20.6, 1.4, 1), (-20.6, 9), (-16, 17.4), (-7.6, 22.4), (2, 23.4), (11.4, 21), (18, 14.4), (20.4, 6.6), (18.4, -1, 1), (15, 6.6), (14, 2.6, 1), (10.4, 8), (6.6, 3), (4, -4.4, 1), (2, 1.6), (0.6, 7), (-1.6, 3, 1), (-5, 7.6), (-7.6, 5.6), (-11.6, 0.6, 1), (-12.6, 6), (-15, 4.6)], H_["b"], H_["l"],
            shade=[([(-21, 12), (-17, 9), (-14, 9.6), (-11.6, 6.6), (-7, 9.6), (-3, 6.6), (0, 10), (2.4, 5), (4.4, -1), (4, -6), (-22, -4)], H_["s"]),
                   ([(5.4, 4), (8, 8), (10.6, 10.4), (14, 6.6), (16.4, 8.6), (18, 4), (21, 9), (22, -3), (6, -3)], H_["s"])])
    #  the light on it: a band that breaks where the hair parts
    p.shape([(-14.6, 12.4, 1), (-10.6, 15.8), (-4.4, 17.4), (-1, 17, 1), (-3.4, 14.8), (-6, 15, 1), (-7.4, 12.8), (-9.4, 13.8, 1), (-11, 11.2), (-12.4, 12.8, 1)], H_["h"])
    p.shape([(6, 17.4, 1), (10.6, 16.4), (14, 13.4), (12.6, 12.6), (10.6, 13.8, 1), (8.8, 13.4), (8, 15.4, 1)], H_["h"])
    p.stamp(-7, 14.6, [".W...", "WWW.W", ".W..."], {"W": "#ffffff"})
    p.line([(3, 23), (3.6, 17), (2, 11)], H_["d"], 0.9)
    p.line([(-13.4, 17), (-15.6, 11), (-15.6, 7)], H_["s"], 0.9)
    if not hood:
        ears(p, ear, True)
    #  and one lock that will not lie down
    if not hood:
        p.shape([(-2.4, 22.4, 1), (-1, 27.6), (3.4, 31.6), (9.6, 32.6, 1), (5.6, 29.4), (3.4, 26), (3.4, 22.4, 1)], H_["b"], H_["l"], shade=[([(0.6, 21), (2, 27), (9, 33), (6, 26)], H_["s"])])


def shoe(p, at, deg, far=False, who="peek"):
    p.f = turn((0, 0), deg, at)
    if who == "peek":
        b, s = (WH["b"], WH["s"]) if not far else (WH["s"], "#a3abd4")
        r = RD["b"] if not far else RD["s"]
        p.shape([(-3.6, 4.4), (-4.4, 1), (-4.2, -2.6, 1), (7.2, -2.6, 1), (7.8, 0), (5.6, 2), (3, 2.6), (2.4, 4.8), (-0.6, 5.4)], r, RD["l"], shade=[([(-5, 0), (3, 0.4), (3, -4), (-5, -4)], RD["s"] if not far else "#8c1238")])
        p.shape([(3.8, -2.4), (7.6, -2.2), (7.6, 0.4), (4.8, 1.8)], b)
        p.line([(-3.8, -2.3), (7, -2.3)], b, 1.5)
        p.line([(0.6, 3.4), (2.6, 2.4)], b, 1.0)
    else:
        b, s = (BK["b"], BK["s"]) if not far else (BK["s"], BK["s"])
        p.shape([(-4, 5), (-4.6, 0), (-4, -2.4), (6.4, -2.6), (8.8, -1), (7.6, 1.8), (4, 3.6), (2.6, 6)], b, BK["l"], shade=[([(0, 3), (6, 1.8), (7, 0.8), (1, 1.4)], BK["h"])])
        p.line([(-4.2, -2.3), (8, -2.3)], RD["b"] if not far else RD["s"], 1.3)
    p.f = lambda x, y: (x, y)


def leg(p, hip, knee, foot, deg, far=False, who="peek"):
    """Her leg: skin, a sock, a shoe much too big for her."""
    sk = SK["s"] if far else SK["b"]
    p.limb([hip + (4.0,), knee + (3.3,), foot + (2.5,)], sk, SK["l"], shade=None if far else SK["s"], side=-0.3)
    q = [(lerp(knee[0], foot[0], t) + (hip[0] - knee[0]) * k, lerp(knee[1], foot[1], t) + (hip[1] - knee[1]) * k) for t, k in ((0, 0.12), (0.5, 0), (1, 0))]
    if who == "peek":
        p.limb([q[0] + (3.7,), q[1] + (3.2,), q[2] + (2.8,)], NV["b"] if not far else NV["s"], NV["l"], shade=None if far else NV["s"], side=-0.3)
        a, b = q[0], q[1]
        p.limb([(lerp(a[0], b[0], 0.12), lerp(a[1], b[1], 0.12), 3.1), (lerp(a[0], b[0], 0.34), lerp(a[1], b[1], 0.34), 3.0)], WH["b"] if not far else WH["s"], flat=True)
    else:
        q0 = (lerp(hip[0], knee[0], 0.62), lerp(hip[1], knee[1], 0.62))
        p.limb([q0 + (4.2,), knee + (4.0,), q[1] + (3.4,), q[2] + (3.0,)], BK["b"] if not far else BK["s"], BK["l"], shade=None if far else BK["h"], side=0.2)
        p.limb([(lerp(q0[0], knee[0], 0.2), lerp(q0[1], knee[1], 0.2), 3.6), (lerp(q0[0], knee[0], 0.75), lerp(q0[1], knee[1], 0.75), 3.5)], RD["b"] if not far else RD["s"], flat=True)
    shoe(p, foot, deg, far, who)


def hand(p, x, y, far=False):
    p.dot(x, y, 3.3, SK["b"] if not far else SK["s"], SK["l"])


def peek_arm(p, sh, el, ha, far=False):
    """A sleeve a size too big, and a mitten of a hand out of it."""
    b, s = (HO["b"], HO["s"]) if not far else (HO["s"], None)
    d = math.dist(el, ha) or 1
    ux, uy = (ha[0] - el[0]) / d, (ha[1] - el[1]) / d
    hand(p, ha[0] + ux * 2.6, ha[1] + uy * 2.6, far)
    p.limb([sh + (3.6,), el + (4.2,), ha + (4.9,)], b, HO["l"], shade=s, side=-0.32, flat=True)
    p.limb([(ha[0] - ux * 2.6, ha[1] - uy * 2.6, 4.7), (ha[0], ha[1], 4.7)], HO["h"] if not far else HO["b"], HO["l"], flat=True, width=0.8)


def tail(p, pts):
    r = [2.0, 2.6, 3.2, 3.6, 2.6]
    p.limb([q + (r[i],) for i, q in enumerate(pts)], HA["b"], HA["l"], shade=HA["s"], side=0.35)


def peek_body(p, at, lean=0, flare=0, blow=0, front=True):
    """Her body, from her hips (`at`) to her neck 17 over them: hoodie open over a sailor top, a skirt."""
    p.f = turn((0, 0), lean, at)
    if not front:
        #  what is behind her: the fin on her back, the hoodie's far side
        p.shape([(-6, 12), (-13, 11.4 + blow * 0.3), (-18.6, 14.6 + blow, 1), (-16, 6), (-8, 2)], HO["b"], HO["l"], shade=[([(-19, 8 + blow * 0.5), (-8, 6), (-6, 0), (-19, 0)], HO["s"])])
        p.f = lambda x, y: (x, y)
        return
    f = flare
    #  the skirt, its pleats
    p.shape([(-6.4, 4.6), (-10.6 - f, -3.4, 1), (-6.4 - f * 0.6, -4.8, 1), (-1.6, -4.2, 1), (3.4 + f * 0.3, -4.9, 1), (7.6 + f * 0.6, -4, 1), (10.6 + f * 0.7, -2.8, 1), (6.6, 4.6)], NV["b"], NV["l"],
            shade=[([(-11 - f, -6), (-4, -6), (-4.4, 4), (-7, 4)], NV["s"]), ([(0.4, 3), (1.6, -6), (4.4, -6), (2.4, 3)], NV["s"])])
    for a, b in ((-4.4, -6.6 - f * 0.6), (0, -1.4), (3.4, 4.2 + f * 0.3)):
        p.line([(a, 3), (b, -4)], NV["l"], 0.8)
    #  the white top
    p.shape([(-6, 14), (-6.4, 4), (0, 2.8), (6.6, 4), (6.4, 14)], WH["b"], WH["l"], shade=[([(-7, 6.4), (8, 5.4), (8, 2), (-7, 2)], WH["s"])])
    #  her hoodie, open: its near side, then the far edge
    p.shape([(-7, 15.6), (-9.4, 8), (-10.4, 0.4, 1), (-2.6, 0.2, 1), (-1.6, 8), (-3.4, 15.4)], HO["b"], HO["l"], shade=[([(-11, 6), (-6, 4), (-1, 3.4), (-1, -1), (-11, -1)], HO["s"])])
    p.shape([(5.6, 15), (6, 8), (6.6, 1.2, 1), (9.8, 1.8, 1), (9.2, 9), (8, 14.6)], HO["s"], HO["l"])
    #  the sailor's collar and its scarf
    p.shape([(-5.4, 17), (-4, 12.6), (1.6, 9.2, 1), (6.6, 12.8), (7, 17)], NV["b"], NV["l"], width=0.9)
    p.line([(-3, 13.6), (1.6, 10.9), (5.6, 13.8)], "#ffffff", 0.8)
    p.shape([(0.6, 10.4, 1), (-2.2, 5.4), (-2.6, 2.4, 1), (0.4, 4), (1.8, 7.6, 1), (3.4, 3.6), (5.8, 1.8, 1), (5.6, 5.4), (2.8, 10.4, 1)], RD["b"], RD["l"], width=0.8)
    p.dot(1.7, 10, 1.5, RD["h"], RD["l"], width=0.8)
    p.f = lambda x, y: (x, y)


def peek_hood(p, at, lean=0):
    """The shark's head, down, about her neck: its teeth, its eye."""
    p.f = turn((0, 0), lean, at)
    p.shape([(5.4, 18.6), (-2, 19.6), (-10, 20), (-14.4, 16.6), (-13.6, 11.4), (-8, 10), (-1, 12.6), (3.4, 14.8)], HO["b"], HO["l"], shade=[([(-16, 14), (-9, 12.6), (4, 15.4), (4, 8), (-16, 8)], HO["s"])])
    for x, y in ((-9.4, 19.4), (-6.2, 18.4), (-3, 17.8), (0.2, 17.4)):
        p.shape([(x - 1.6, y + 0.8, 1), (x + 0.2, y - 3.2, 1), (x + 1.8, y + 0.4, 1)], "#ffffff")
    p.dot(-11.4, 15, 1.05, "#15172e")
    p.f = lambda x, y: (x, y)



# ── the shark's head, up over hers ──
def shark_hood(p, at, tilt, blow, behind=False):
    p.f = skull(tilt, at)
    if behind:
        p.shape([(-16, 14), (-22, 4), (-22, -8), (-17, -17), (-4, -19), (10, -17), (18, -8), (18, 10)], HO["s"], HO["l"])
        return
    #  a dome over her crown, its snout out over her brow, its teeth down along the edge of it; her fringe and her face look out of its mouth
    p.shape([(-17, -15), (-23, -7), (-24, 5), (-20, 17), (-10, 25), (3, 26.6), (15, 23.6), (23.5, 15.6), (24, 10.4, 1), (17, 11.6), (8, 13.4), (-2, 13.4), (-10, 9.4), (-13.4, 2), (-13.6, -7), (-11, -14.6, 1)], HO["b"], HO["l"],
            shade=[([(-25, -4), (-20, -2), (-18.6, 8), (-13, 14.4), (-4, 17), (8, 17), (16, 15), (25, 12), (24, 8), (-6, 4), (-10, -18), (-26, -18)], HO["s"]), ([(-12, 21.6), (-4, 24.4), (6, 24.6), (3, 23), (-5, 22), (-11, 19.4)], HO["h"])])
    for x, y, dx, dy in ((-13.4, -5, 4, -0.6), (-13, 0.6, 4, -1.4), (-10.6, 6, 3.4, -2.8), (-6.4, 9.8, 2, -4), (-1, 12, 0.6, -4.4), (5, 12.4, 0, -4.6), (11, 11.8, -0.4, -4.4), (17, 10.6, -0.8, -4.2)):
        nx, ny = -dy * 0.62, dx * 0.62
        p.shape([(x - nx, y - ny, 1), (x + dx, y + dy, 1), (x + nx, y + ny, 1)], "#ffffff", WH["l"], width=0.7)
    #  its eye, and the fin on top of it
    p.dot(-8.6, 17.4, 2.0, "#15172e")
    p.stamp(-8.6, 17.6, ["NNN.", "WWNN", "WNNN", ".NN."], {"N": "#15172e", "W": "#ffffff"})
    p.shape([(6, 25.4), (0, 31), (-9.6, 35.5, 1), (-7.4, 29), (-8.6, 23.4)], HO["b"], HO["l"], shade=[([(-10, 22), (-9.6, 35), (-3.4, 28), (4, 24)], HO["s"])])
    for i in range(3):
        p.line([(-19.6 + i * 1.9, 4), (-20 + i * 1.9, -0.6)], HO["l"], 0.7)


# ── Akane ──
def horn(p, near, far_col=False):
    pts = [(-9.6, 13), (-13.4, 22), (-13.6, 30), (-9.4, 37, 1), (-8.4, 30), (-6.4, 23), (-3.2, 17)] if near else [(9, 17.4), (12.4, 24), (13.6, 30), (18.4, 36, 1), (18.4, 28), (17, 20), (14.6, 14)]
    p.shape(pts, BK["b"], BK["l"], shade=[([(-15, 12), (-14.4, 31), (-9.4, 37), (-11.4, 28), (-9, 16)] if near else [(15, 12), (18.4, 22), (18.4, 36), (15.6, 26), (13, 16)], BK["s"])])
    for a, b in (((-13.4, 22.4), (-6.8, 21.4)), ((-13.6, 27.4), (-8.2, 27))) if near else (((11.6, 22), (17.4, 21)), ((13.2, 27.2), (18.4, 26.4))):
        p.line([a, ((a[0] + b[0]) / 2, a[1] - 1.4), b], RD["b"], 1.9)


def akane_head(p, at, tilt=0, blow=(0, 0), eyes="stern", mouth="flat", ear=0, hood=False, back=True, front=True):
    base = skull(tilt, at)
    hair = sway(p, base, *blow, reach=34)
    if back:
        p.f = hair
        #  what falls behind her neck; and the great length of it, falling close behind her in two long locks that come to a point (kept slim: any wider and it looks like a wing)
        p.shape([(-12, 16), (-19, 8), (-20, -4), (-19, -15), (-13, -19, 1), (-9, -13), (8, -13), (13.4, -17, 1), (17, -8), (18, 6), (12, 17)], SI["d"], SI["l"])
        p.limb([(-13, 6, 3.6), (-17.6, -4, 3.8), (-18.6, -15, 3.4), (-18, -25, 2.4), (-20, -33, 0.3)], SI["s"], SI["l"], shade=SI["d"], side=-0.4)
        p.limb([(-14, 12, 3), (-20.6, 5, 4), (-23.4, -5, 4.2), (-23.6, -16, 3.5), (-25, -26, 2.2), (-28.6, -33, 0.3)], SI["b"], SI["l"], shade=SI["s"], side=-0.36)
        p.line([(-17.6, 9.6), (-23.4, 3), (-25.4, -5), (-25.4, -12)], SI["h"], 1.4)
    if not front:
        return
    p.f = base
    #  her far horn; her face; her near ear, long and pointed
    horn(p, False)
    p.shape([(14.6, 1), (20, 3.4), (24.4, 7, 1), (20, -1.4), (15, -4)], SK["b"], SK["l"], shade=[([(15, 0), (22, 4), (18, -3)], SK["s"])])
    p.shape(FACE, SK["b"], SK["l"], shade=[([(-13, 14), (-13, 1), (-9, 3.4), (-3, 5), (3, -2.6), (6, 5), (11, 5.6), (17, 2), (17, 14)], SK["s"])])
    face(p, eyes, mouth, blush=eyes in ("joy", "hurt", "arc"))
    p.f = hair
    p.shape([(12.4, 12), (15.4, 4), (14.4, -5), (15.4, -17, 1), (19.4, -9), (20.4, 1), (17.6, 11)], SI["b"], SI["l"], shade=[([(13, -4), (17.4, -4), (21, -8), (16, -19)], SI["s"]), ([(18.4, 8), (18.4, -4), (22, -4), (22, 8)], SI["s"])])
    #  the near lock, long, past her chin
    p.shape([(-10.6, 14), (-17, 8), (-18.6, 0), (-17.6, -9), (-18.4, -18), (-16.4, -26.5, 1), (-12.4, -18), (-10.4, -9), (-10, 0), (-8, 7)], SI["b"], SI["l"], shade=[([(-20, -6), (-16, -4), (-14.4, -12), (-12, -16), (-15, -28), (-21, -20)], SI["s"]), ([(-10, 6), (-12.6, -1), (-12.6, -9), (-9, -9), (-8, 6)], SI["s"])])
    p.f = base
    p.shape([(-13, 2.6), (-19, 6), (-26.4, 9.4, 1), (-22.4, 0.6), (-17, -3.4), (-13, -4)], SK["b"], SK["l"], shade=[([(-14, 1), (-19.4, 3.4), (-24, 7.4), (-20.6, 0), (-14, -3)], SK["s"])])
    #  the top of her head and her fringe: long points, the middle one down past her eyes
    p.shape([(-18, 4, 1), (-19.4, 11), (-15, 18.4), (-7, 22.6), (2, 23.4), (12, 21.2), (18.6, 14.4), (20, 6.6), (17.4, -2, 1), (15, 6.4), (13.4, 1.6, 1), (10.4, 8.4), (6.8, 2.6), (3.2, -7, 1), (1.6, 1), (0.4, 7), (-2.4, 1.8, 1), (-5, 7.8), (-8, 5), (-11.8, -1, 1), (-12.6, 6), (-15, 5)], SI["b"], SI["l"],
            shade=[([(-21, 12), (-17, 9), (-14, 9.6), (-11.6, 6), (-7, 9.8), (-3, 6), (0, 10), (2.4, 4), (3.6, -3), (3, -8), (-22, -4)], SI["s"]), ([(5.4, 3), (8, 8), (10.6, 10.4), (14, 6), (16.4, 8.6), (18, 3), (21, 9), (22, -4), (6, -4)], SI["s"])])
    p.shape([(-14.4, 11.8, 1), (-10.6, 15.6), (-4.4, 17.4), (-1, 17, 1), (-3.4, 14.6), (-6, 14.8, 1), (-7.4, 12.6), (-9.4, 13.6, 1), (-11, 11), (-12.4, 12.4, 1)], SI["h"])
    p.shape([(6, 17.4, 1), (10.6, 16.4), (14, 13.4), (12.6, 12.4), (10.6, 13.8, 1), (8.8, 13.2), (8, 15.4, 1)], SI["h"])
    p.stamp(8.6, 15.6, [".W...", "WWW.W", ".W..."], {"W": "#ffffff"})
    p.line([(3, 23), (3.4, 16), (1.6, 10)], SI["d"], 0.9)
    p.line([(-13, 17.6), (-15.4, 11), (-15.4, 7)], SI["s"], 0.9)
    horn(p, True)


def akane_arm(p, sh, el, ha, far=False):
    """Bare at the shoulder, then a black sleeve of armour with a red plate on it, and a black fist."""
    d = math.dist(el, ha) or 1
    ux, uy = (ha[0] - el[0]) / d, (ha[1] - el[1]) / d
    b, s, r = (BK["b"], BK["s"], RD["b"]) if not far else (BK["s"], None, RD["s"])
    p.limb([sh + (3.1,), (lerp(sh[0], el[0], 0.6), lerp(sh[1], el[1], 0.6), 2.6), el + (2.6,)], SK["b"] if not far else SK["s"], SK["l"], shade=SK["s"], side=-0.3)
    p.dot(ha[0] + ux * 2.4, ha[1] + uy * 2.4, 3.4, b, BK["l"])
    p.limb([(lerp(sh[0], el[0], 0.68), lerp(sh[1], el[1], 0.68), 3.2), el + (3.7,), (ha[0], ha[1], 3.4)], b, BK["l"], shade=s, side=-0.3, flat=True)
    m = (lerp(el[0], ha[0], 0.42), lerp(el[1], ha[1], 0.42))
    p.limb([(m[0] - ux * 2, m[1] - uy * 2, 1.9), (m[0] + ux * 2.2, m[1] + uy * 2.2, 1.7)], r, flat=True)
    if not far:
        p.line([(m[0] - ux * 1.6 - uy * 1.2, m[1] - uy * 1.6 + ux * 1.2), (m[0] + ux * 1.6 - uy * 1.2, m[1] + uy * 1.6 + ux * 1.2)], RD["h"], 0.8)


def akane_body(p, at, lean=0, flare=0, blow=0, front=True):
    p.f = turn((0, 0), lean, at)
    if not front:
        #  her sword in its scabbard, behind her hip
        p.limb([(5, 5, 1.9), (-8, 0.6, 2.1), (-21, -5.6 + blow * 0.4, 1.7)], RD["s"], RD["l"], shade="#7a1032", side=0.3)
        if not p.drawn:
            p.limb([(4, 4.8, 2.6), (6.4, 5.6, 2.6)], "#ffce4a", "#7a4a18", flat=True)
            p.limb([(6.6, 5.7, 1.7), (14.6, 8.4, 1.6)], BK["b"], BK["l"])
        p.f = lambda x, y: (x, y)
        return
    #  shorts, and over them two plates that hang from her belt
    p.shape([(-6, 5), (-7.4, -1), (-7, -4, 1), (0, -3.4), (7, -4, 1), (7, -1), (6, 5)], BK["b"], BK["l"], shade=[([(-8, -1.6), (8, -1.6), (8, -5), (-8, -5)], BK["s"])])
    #  her suit, close about her, a light down its near side; her neck in its high collar
    p.shape([(-4.6, 17), (-6.4, 13), (-5.4, 8), (-5.8, 3), (5.8, 3), (5.6, 8), (6.4, 13), (5, 17)], BK["b"], BK["l"], shade=[([(1.4, 17), (2.4, 8), (1.4, 2), (8, 2), (8, 17)], BK["s"]), ([(-5.6, 13), (-4.4, 8), (-4.4, 4.4), (-3, 4.6), (-2.6, 9), (-3.4, 13.4)], BK["h"])])
    p.line([(-5.4, 14.6), (0.6, 11.4), (5.8, 14.2)], BK["h"], 0.9)
    p.shape([(-1.2, 13, 1), (3.6, 12.8, 1), (3.4, 10.4, 1), (-0.8, 10.4, 1)], RD["b"])
    p.shape([(-4, 18.4), (-4.4, 15.4), (0.8, 14.4), (5, 15.4), (4.8, 18.4)], BK["b"], BK["l"], shade=[([(-4, 16.4), (5, 16.4), (5, 15.2), (-4, 15.2)], RD["b"])])
    #  her belt
    p.limb([(-6.2, 3.6, 1.4), (0, 2.8, 1.4), (6.2, 3.6, 1.4)], RD["b"], RD["l"], flat=True, width=0.9)
    p.dot(1, 2.9, 1.5, "#ffce4a", "#7a4a18", width=0.8)
    f = flare
    p.shape([(-6.6, 2.6, 1), (-11 - f, -4.6, 1), (-7.4 - f, -6.6, 1), (-3, 1.8, 1)], BK["b"], BK["l"], shade=[([(-11.4 - f, -4), (-7 - f * 0.9, -5.4), (-6.4 - f * 0.9, -7.4), (-12 - f, -6)], RD["b"])])
    p.shape([(4, 1.8, 1), (7.4 + f * 0.6, -5.8, 1), (10 + f * 0.6, -4, 1), (6.8, 2.8, 1)], BK["s"], BK["l"], shade=[([(7 + f * 0.5, -4.6), (10 + f * 0.6, -3), (11 + f * 0.6, -7)], RD["s"])])
    p.f = lambda x, y: (x, y)


# ── poses: where everything is, for either of them ──
def knee_of(hip, foot, far=False, L=9.4):
    """Where her knee is: her thigh and her shin as long as each other, bent forward."""
    dx, dy = foot[0] - hip[0], foot[1] - hip[1]
    d = math.hypot(dx, dy)
    h = math.sqrt(max(L * L - d * d / 4, 0))
    return ((hip[0] + foot[0]) / 2 - dy / (d or 1) * h, (hip[1] + foot[1]) / 2 + dx / (d or 1) * h)


def P(hip=(0, 21.4), lean=0, head=(0, 0), tilt=0, blow=(0, 0), near=((-6, -5.8), (-8, -11.4)), far=((5.6, -5), (8, -10)), nfoot=(-6.8, 3.4, 0), ffoot=(6.6, 3.8, 0), tail=((-13, -9), (-21, -7), (-24, 1), (-20, 7)), flare=0, fin=0, **k):
    """A pose. Hands and elbows are from the shoulder, the head from where it sits, the tail from her hips; a foot is (x, y, how it is turned)."""
    t = turn((0, 0), lean, hip)
    sh, fs = t(-6.6, 14.2), t(6.4, 14.2)
    off = lambda a, b: (a[0] + b[0], a[1] + b[1])
    nh, fh = t(-3.4, -1.4), t(3.4, -1.4)
    q = dict(hip=hip, lean=lean, tilt=tilt, blow=blow, flare=flare, fin=fin, head=off(t(1.2, 16.2), head), near=(sh, off(sh, near[0]), off(sh, near[1])), far=(fs, off(fs, far[0]), off(fs, far[1])),
             nleg=(nh, knee_of(nh, nfoot), nfoot[:2], nfoot[2]), fleg=(fh, knee_of(fh, ffoot), ffoot[:2], ffoot[2]), tail=((hip[0] - 4, hip[1] - 2),) + tuple(off(hip, a) for a in tail))
    q.update(k)
    return q


def stride(t):
    """Where a foot is, t of the way round a stride: down in front of her, back under her, up behind and through."""
    t %= 1
    if t < 0.42:
        k = t / 0.42
        return (lerp(12.6, -12.6, k), 3.4 + max(0, k - 0.75) * 9, lerp(16, 0, min(k * 5, 1)) - max(0, k - 0.6) * 95)
    k = (t - 0.42) / 0.58
    e = k * k * (3 - 2 * k)
    return (lerp(-12.6, 12.6, e) - 5 * math.sin(math.pi * k) * (1 - k), 5.4 + 12 * math.sin(math.pi * k ** 0.75) - 2 * k, lerp(-46, 18, k ** 0.8))


def running(i, n=8, **k):
    t = i / n
    a = 2 * math.pi * t
    bob = 1.7 * math.cos(2 * a - 0.9)
    arm = math.cos(a - 0.2)                                    # (the near arm goes with the far leg)
    na = ((-5.6 - 3.4 * arm, -5.4 + 1.5 * abs(arm)), (-1.6 - 8.2 * arm, -10 + 3.6 * max(-arm, 0) + 1.6 * max(arm, 0)))
    fa = ((1.4 + 4 * arm, -5.4), (5 + 6.4 * arm, -8.6 + 4.6 * max(arm, 0)))
    w = math.sin(2 * a)
    return P(**{**dict(hip=(-1, 21 + bob), lean=-17, head=(1.6, -0.8), tilt=-3, blow=(-8.5 - 1.4 * w, 5.4 + 2.6 * w), near=na, far=fa, nfoot=stride(t), ffoot=stride(t + 0.5),
                     tail=((-12, -3 + w), (-20, 1 - w), (-27, 1 - 2.4 * w), (-33, 5 + 3 * w)), flare=2 + w, fin=1.6 * w, ear=-1.5, eyes="open", mouth="smile"), **k})


def standing(i, **k):
    d = [0, -0.5, -1, -0.5][i]
    return P(**{**dict(head=(0, d), near=((-6.4, -5.4), (-9.4, -10.6 + d * 0.8)), far=((5.6, -4.6), (9.4, -9 + d * 0.8)), blow=(-0.4 * i, 0), tail=((-13, -9), (-21, -7 + d), (-24 - d, 1), (-20 + 2 * d, 7 + d)), eyes="open", mouth="smile"), **k})


def poses(joy="joy", calm="open", mouth="smile", fight="stern", glad="joy", gladm="joy"):
    """All of them, by name."""
    o = {}
    base = dict(eyes=calm, mouth=mouth)
    for i in range(4):
        o["idle", i] = standing(i, **base)
    o["blink", 0] = standing(1, eyes="shut", mouth=mouth)
    for i in range(8):
        o["run", i] = running(i, **base)
        o["glee", i] = running(i, eyes=glad, mouth=gladm)
    o["rise", 0] = P(hip=(0, 23), lean=-9, head=(0.6, 0), tilt=4, blow=(-6, -5), near=((-6.4, -4), (-10, -9)), far=((8, 1), (15.4, 6)), nfoot=(-8.4, 5.6, -58), ffoot=(8.6, 13.6, -14), tail=((-10, -8), (-15, -14), (-22, -16), (-27, -12)), flare=0, fin=-2, ear=-2, **base)
    o["top", 0] = P(hip=(0, 22), lean=-4, tilt=0, blow=(-5, 3), near=((-7, -2), (-12.4, -3)), far=((6.6, 0), (11.6, 2.6)), nfoot=(-7, 8.6, -44), ffoot=(7.4, 13.4, -18), tail=((-12, -4), (-19, -5), (-25, 0), (-26, 7)), flare=2, fin=1, **base)
    for i in range(2):
        o["fall", i] = P(hip=(0, 23), lean=3, tilt=-5, blow=(-6 - i, 14 + 2 * i), near=((-7, 2.4), (-11.4, 7.4 + i)), far=((6, 3.4), (10, 8.6 - i)), nfoot=(-6, 6, -22), ffoot=(5.6, 9.6, -34), tail=((-11, 0), (-16, 8), (-16, 16), (-21 - i, 22)), flare=4 + i, fin=4, ear=1.5, **{**base, "mouth": "ow" if calm == "open" else mouth})
    o["hurt", 0] = P(hip=(-1, 22), lean=14, head=(-1, 0), tilt=12, blow=(6, 4), near=((-5, 4), (-10, 9)), far=((7, 1), (13, 4)), nfoot=(4, 6, 24), ffoot=(11, 10, 34), tail=((-9, -7), (-12, -15), (-19, -17), (-22, -11)), flare=3, eyes="hurt", mouth="ow", ear=3, over=True)
    for i in range(2):
        o["win", i] = P(hip=(0, 21.4 + 5 * i), lean=0, tilt=5 - 8 * i, blow=(-2, -2 + 8 * i), near=((-7, -4), (-3.4, -8.6)), far=((9.6, 3), (17.4, 11 + i)), nfoot=(-5.4, 3.4 + 4.4 * i, -20 * i), ffoot=(5.6, 3.8 + 8 * i, -26 * i), tail=((-13, -6), (-20, 0), (-20, 8), (-26, 13)), flare=3 * i, eyes=glad if joy == "joy" else joy, mouth=gladm)
    o["duck", 0] = P(hip=(-1, 13), lean=-16, head=(1, -1.4), tilt=-6, blow=(-1, 3), near=((-3, -6), (4, -10.4)), far=((4, -5), (7, -9)), nfoot=(-6.4, 3.4, 0), ffoot=(6.4, 3.8, 0), tail=((-12, -4), (-20, 0), (-24, 8), (-20, 14)), flare=4, over=True, **base)
    #  a swing: drawn back over her shoulder, all her weight behind her; through, stepping out long and low; and on round
    o["swing", 0] = P(hip=(-3, 20), lean=10, head=(-0.6, 0), tilt=4, blow=(3, 0), near=((-6.4, 1), (-6.6, 8.4)), far=((-1, 3), (-9.4, 6.4)), nfoot=(-8, 3.4, 0), ffoot=(7.4, 7.6, 14), tail=((-11, -8), (-17, -12), (-24, -9), (-27, -2)), flare=1, eyes=fight, mouth="flat")
    o["swing", 1] = P(hip=(4, 17), lean=-20, head=(1.4, -0.6), tilt=-5, blow=(-15, 8), near=((6.4, -5.4), (16, -6.4)), far=((5, -3), (11, -4)), nfoot=(-11, 4.6, -34), ffoot=(14.6, 3.8, 0), tail=((-13, 1), (-21, 5), (-29, 3), (-35, 8)), flare=5, fin=3, eyes=fight, mouth="yell", over=True)
    o["swing", 2] = P(hip=(4, 18), lean=-10, head=(1, 0), tilt=-1, blow=(-9, -1), near=((3, -6), (11, -2)), far=((9, 0), (17, 5)), nfoot=(-9, 3.8, -16), ffoot=(12, 3.8, 0), tail=((-12, -5), (-20, -5), (-26, 1), (-32, 1)), flare=2, eyes=fight, mouth="grin", over=True)
    for i in range(3):
        o["swing", i]["drawn"] = True
    for i in range(8):
        o["spin", i] = P(hip=(-2, 19), lean=-34, head=(-2, -4), tilt=-16, blow=(-9, 6), near=((3, -5), (9.4, -8)), far=((3, -5), (7, -8)), nfoot=(8, 11, -10), ffoot=(11, 13, -10), tail=((-9, 5), (-12, 14), (-8, 22), (-1, 26)), flare=3, eyes="arc", mouth="arc", over=True, whirl=-45 * i)
    #  up in the air (Akane, at the dragon that flies): leaning into the wind, her legs trailing, all her hair streaming out behind her; the
    #  same going up and going down; and her swing there, with nothing under her feet
    fast = dict(tail=((-13, 0), (-21, 3), (-29, 1), (-35, 5)), eyes=fight, mouth=mouth)
    for i in range(4):
        w = math.sin(math.pi * i / 2)
        v = math.cos(math.pi * i / 2)
        o["fly", i] = P(**{**dict(hip=(-3, 21 + 0.8 * w), lean=-27, head=(1.6, -0.6), tilt=2, blow=(-15 - 1.4 * v, 13 + 3 * w), near=((-7, -2.4), (-12.6, 1.6 + w)), far=((6.4, -2), (12.4, 1.6)), nfoot=(-15, 10.4 + w, -52), ffoot=(-7, 6.6 - w, -34), flare=4 + v, fin=2 * w), **fast})
    o["climb", 0] = P(**{**dict(hip=(-2, 21), lean=-14, head=(1, 0), tilt=11, blow=(-13, -3), near=((-6.6, -5), (-11.4, -9)), far=((6.6, 2.4), (12, 8.6)), nfoot=(-11.6, 6, -58), ffoot=(-3, 4, -48), flare=1, fin=-2), **fast})
    o["dive", 0] = P(**{**dict(hip=(-4, 23), lean=-40, head=(1.6, -1.6), tilt=-9, blow=(-13, 21), near=((-7.6, 1), (-13.6, 6)), far=((5.6, -4), (10.6, -6.4)), nfoot=(-17, 17, -40), ffoot=(-12, 12.6, -30), flare=6, fin=4), **fast})
    for i, (nf, ff, blow) in enumerate((((-13, 8, -40), (-2, 6, -20), (-6, 6)), ((-17, 11, -58), (-6, 7, -30), (-17, 10)), ((-15, 9, -50), (-4, 6, -26), (-14, 4)))):
        q = P(**[dict(hip=(-3, 21), lean=6, head=(-0.6, 0), tilt=4, near=((-6.4, 1), (-6.6, 8.4)), far=((-1, 3), (-9.4, 6.4)), flare=2),
                 dict(hip=(2, 19), lean=-28, head=(1.4, -0.6), tilt=0, near=((6.4, -5.4), (16, -6.4)), far=((5, -3), (11, -4)), flare=6, over=True),
                 dict(hip=(1, 20), lean=-16, head=(1, 0), tilt=1, near=((3, -6), (11, -2)), far=((9, 0), (17, 5)), flare=3, over=True)][i],
              nfoot=nf, ffoot=ff, blow=blow, eyes=fight, mouth=("flat", "yell", "grin")[i])
        q["drawn"] = True
        o["airswing", i] = q
    return o


def draw(q, who="peek", hood=False):
    p = Pen(W, H, FOOT)
    p.drawn = q.get("drawn", False)                      # (her sword is in her hands, not its scabbard)
    if q.get("whirl") is not None:
        #  (head over heels: the pen itself is turned, about her middle)
        p.c.translate(1, 30)
        p.c.rotate(math.radians(q["whirl"]))
        p.c.translate(-1, -30)
    head, body, arm = (peek_head, peek_body, peek_arm) if who == "peek" else (akane_head, akane_body, akane_arm)
    if who == "peek":
        tail(p, q["tail"])
    if hood:
        shark_hood(p, q["head"], q["tilt"], q["blow"], behind=True)
    else:
        head(p, q["head"], q["tilt"], q["blow"], back=True, front=False)
    body(p, q["hip"], q["lean"], blow=q["fin"], front=False)
    arm(p, *q["far"], far=True)
    leg(p, *q["fleg"], far=True, who=who)
    leg(p, *q["nleg"], who=who)
    body(p, q["hip"], q["lean"], q["flare"])
    if who == "peek" and not hood:
        peek_hood(p, q["hip"], q["lean"])
    if not q.get("over"):
        arm(p, *q["near"])
    head(p, q["head"], q["tilt"], q["blow"], q["eyes"], q["mouth"], q.get("ear", 0), back=False, hood=hood)
    if hood:
        shark_hood(p, q["head"], q["tilt"], q["blow"])
    p.f = lambda x, y: (x, y)
    if q.get("over"):
        arm(p, *q["near"])
    return p.done()


#  the order they are in, in the sheet (src/world.rs's `girl_frame` knows it)
ORDER = [("idle", i) for i in range(4)] + [("blink", 0)] + [("run", i) for i in range(8)] + [("glee", i) for i in range(8)] + [("rise", 0), ("top", 0), ("fall", 0), ("fall", 1), ("hurt", 0), ("win", 0), ("win", 1), ("duck", 0)] + [("swing", i) for i in range(3)] + [("spin", i) for i in range(8)] + [("fly", i) for i in range(4)] + [("climb", 0), ("dive", 0)] + [("airswing", i) for i in range(3)]
CAST = [("peek", False, poses()), ("peek", True, poses()), ("akane", False, poses(joy="shut", calm="stern", mouth="flat", glad="stern", gladm="smile"))]


def everything():
    """The pictures of all three (Peek, Peek with the shark's head up, Akane), each trimmed; and where in each her feet are, and where in it
    her two hands are from there (the near one's, then the far one's; up is up), and her two ankles."""
    pics, feet = [], []
    for who, hood, o in CAST:
        for k in ORDER:
            im = draw(o[k], who, hood)
            x0, y0, x1, y1 = im.getbbox()
            pics.append(im.crop((x0, y0, x1, y1)))
            feet.append((FOOT[0] - x0, FOOT[1] - y0))
    hands = []
    for k in ORDER:
        for arm in ("near", "far"):
            _, el, ha = CAST[0][2][k][arm]
            d = math.dist(el, ha) or 1
            hands.append((round(ha[0] + (ha[0] - el[0]) / d * 2.6), round(ha[1] + (ha[1] - el[1]) / d * 2.6)))
    heels = [tuple(round(v) for v in CAST[0][2][k][leg][2]) for k in ORDER for leg in ("nleg", "fleg")]
    return pics, feet, hands, heels


def chip(who, lit):
    """Her face, to choose her by: 48 across, the corners off it; dim until she is the one."""
    h, o = [(c[0], c[2]) for c in CAST if not c[1]][0 if who == "peek" else 1]
    im = Image.new("RGBA", (48, 48), rgba("#5c4f86" if lit else "#1b1a2c"))
    d = im.load()
    for y in range(48):
        for x in range(48):
            if (x + y) // 6 % 2 == 0 and lit:
                d[x, y] = rgba("#6d5f9c" if who == "peek" else "#7a3550")
            elif lit and who != "peek":
                d[x, y] = rgba("#682a46")
    her = draw(o["idle", 0], h)
    im.alpha_composite(her.crop((FOOT[0] - 23, FOOT[1] - 78, FOOT[0] + 25, FOOT[1] - 30)))
    if not lit:
        px = im.load()
        for y in range(48):
            for x in range(48):
                r, g, b, a = px[x, y]
                px[x, y] = (int(r * 0.42 + 8), int(g * 0.42 + 8), int(b * 0.46 + 14), 255)
    edge = rgba("#ffffff" if lit else "#6a6f90")
    px = im.load()
    for i in range(48):
        for x, y in ((i, 0), (i, 47), (0, i), (47, i)):
            px[x, y] = edge
    for x, y in ((0, 0), (1, 0), (2, 0), (0, 1), (0, 2)):
        for q in ((x, y), (47 - x, y), (x, 47 - y), (47 - x, 47 - y)):
            px[q] = (0, 0, 0, 0)
    for x, y in ((1, 1), (2, 1), (1, 2)):
        for q in ((x, y), (47 - x, y), (x, 47 - y), (47 - x, 47 - y)):
            px[q] = edge
    return im


def rgba(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4)) + (255,)


if __name__ == "__main__":
    if len(sys.argv) < 2:
        #  the sheets by themselves, to look at: a row for each thing she does
        for name, cast in (("peek", CAST[:2]), ("akane", CAST[2:])):
            rows = [[draw(o[k], who, hood) for k in ORDER if k[0] in keys] for who, hood, o in cast for keys in (("idle", "blink"), ("run",), ("glee",), ("rise", "top", "fall", "hurt"), ("win", "duck", "swing"), ("spin",), ("fly", "climb", "dive"), ("airswing",))]
            im = Image.new("RGBA", (W * 8, H * len(rows)), (0, 0, 0, 0))
            for y, r in enumerate(rows):
                for x, f in enumerate(r):
                    im.alpha_composite(f, (x * W, y * H))
            im.save(Path(__file__).parent / f"sheet_{name}.png", optimize=True)
        sys.exit()
    out = sys.argv[1]
    want = sys.argv[2].split(",") if len(sys.argv) > 2 else None
    rows = []
    for who, hood, o in CAST:
        rows.append([draw(q, who, hood) for k, q in o.items() if not want or k[0] in want])
    n, z = 8, int(sys.argv[3]) if len(sys.argv) > 3 else 2
    lines = [r[i:i + n] for r in rows for i in range(0, len(r), n)]
    sheet = Image.new("RGBA", (W * max(map(len, lines)), H * len(lines)), (96, 132, 168, 255))
    for y, r in enumerate(lines):
        for x, im in enumerate(r):
            sheet.alpha_composite(im, (x * W, y * H))
    sheet.resize((sheet.width * z, sheet.height * z), 0).save(out)
