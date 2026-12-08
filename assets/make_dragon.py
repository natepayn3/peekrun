"""The Bone Dragon, at the end of the Barrens, as pixel art: the bones of one of the wasteland's giants, got up again. make_world.py hands
these to make_sprites.py with the rest of the world, and src/atlas.rs says where each is.

It faces left, towards Peek, and is drawn in parts so the game can move them: its ribcage and spine (the wall), a wing of bare finger bones
with rags of skin between them (three pictures of it beating), a knuckle of its neck, its skull, its lower jaw (four pictures, from shut to
wide open), its claw (three pictures, from flat on the ground to raised to slam). Each of those also comes white, for the moment it is hit.
Then what it spits (a bone, turning: eight pictures), the bone Peek swings (sixteen pictures, all the way round), the bone spikes its slam
sends along the ground (three pictures, rising), and the heap it falls into.

Every part is laid out in the same space, the dragon's own: x to the right and y down from where it stands (its middle, on the ground), in the
view's pixels. OFFSET says where the corner of each part's picture is in that space; the game (world.rs, `dragon`) keeps the same numbers.
"""
import math

from PIL import Image, ImageDraw

from make_world import C, lit, mixc, new, quad, rim, solid, thick

BONE, BONE_D, BONE_DD, SOCKET = "#e2d4b6", "#a8987e", "#76684f", "#2a1e18"
LINE = "#3a2a22"          # the dark line round each part
HOT = "#ff6a2a"           # the fire in it

#  where the corner of each part's picture is, in the dragon's own space (see world.rs)
OFFSET = {
    "BODY": (-24, -292),
    "WING": (-180, -342),
    "SKULL": (-124, -272),
    "JAW": (-124, -272),
    "CLAW": (-108, -132),
    "VERT": (-13, -13),
    "PILE": (-150, -96),
}
HINGE = (112, 66)          # where the jaw turns, in the skull's (and the jaw's) picture
ELBOW = (96, 20)           # and the claw, in its own
SHOULDER = (236, 198)      # and the wing, in its own
JAW_OPEN = [0, 12, 24, 36]
CLAW_UP = [0, 22, 44]
WING_BEAT = [0, -7, -14]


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

def skull():
    """Its head, facing left, without its lower jaw: a long snout, a heavy brow over a deep socket, horns sweeping back, a frill of spikes,
    a row of teeth and a fang at the front."""
    im = new(150, 140)
    d = ImageDraw.Draw(im)
    #  the far horn, darker, then the near one
    taper(d, quad((116, 30), (140, 30), (147, 3)), BONE_D, 10, 3)
    taper(d, quad((98, 24), (112, 4), (140, 1)), BONE, 11, 3)
    #  the frill: spikes along the back of its head
    for x, y, h in ((92, 22, 8), (104, 20, 10), (118, 24, 11), (128, 34, 9)):
        d.polygon([(x - 4, y + 3), (x + 4, y + 1), (x + 6, y - h)], fill=C(BONE_D))
    head = [(6, 60), (14, 51), (40, 44), (62, 36), (80, 24), (100, 18), (118, 22), (130, 36), (132, 52), (124, 64), (106, 70), (70, 68), (36, 67), (12, 66)]
    d.polygon(head, fill=C(BONE))
    #  shade under its cheek and along its jaw line
    d.polygon([(12, 66), (36, 62), (70, 62), (106, 64), (124, 60), (124, 64), (106, 70), (70, 68), (36, 67)], fill=C(BONE_D))
    d.polygon([(86, 48), (112, 46), (126, 54), (118, 60), (96, 58)], fill=C(BONE_D))
    #  cracks
    d.line([(58, 40), (54, 48), (60, 54), (56, 60)], fill=C(BONE_DD))
    d.line([(112, 26), (118, 34), (114, 40)], fill=C(BONE_DD))
    #  the socket under a heavy brow that slopes down to the snout (it scowls), and its nostril
    d.ellipse([74, 33, 100, 53], fill=C(SOCKET))
    d.ellipse([78, 36, 98, 52], fill=C("#170f0c"))
    taper(d, [(64, 36), (80, 30), (102, 26)], BONE_DD, 5, 3)
    taper(d, [(64, 34), (80, 28), (102, 24)], lit(BONE, 0.25), 3, 2)
    d.ellipse([12, 52, 22, 58], fill=C(SOCKET))
    #  teeth down from its upper jaw, and a long fang at the front
    for n in range(9):
        x = 26 + n * 9
        h = 7 if n % 2 == 0 else 5
        d.polygon([(x - 3, 66), (x + 3, 66), (x, 66 + h)], fill=C("#f6efdc"))
    d.polygon([(14, 65), (21, 65), (17, 80)], fill=C("#f6efdc"))
    rim(im, lit(BONE, 0.35), -1, -1)
    return outlined(im)


def jaw(angle):
    """Its lower jaw, shut or open `angle` degrees about HINGE: when open, its throat is seen, lit by the fire in it."""
    im = new(150, 140)
    d = ImageDraw.Draw(im)
    hx, hy = HINGE
    jaw = new(150, 140)
    j = ImageDraw.Draw(jaw)
    j.polygon([(116, 58), (126, 66), (122, 78), (100, 84), (64, 82), (34, 80), (16, 74), (18, 67), (60, 70), (104, 68)], fill=C(BONE))
    j.polygon([(122, 76), (100, 84), (64, 82), (34, 80), (16, 74), (40, 76), (70, 77), (104, 76)], fill=C(BONE_D))
    for n in range(8):
        x = 30 + n * 10
        j.polygon([(x - 3, 69), (x + 3, 69), (x, 62 if n % 2 else 64)], fill=C("#f6efdc"))
    j.polygon([(22, 68), (28, 68), (24, 56)], fill=C("#f6efdc"))
    if angle:
        #  the throat: dark, and red-hot further in
        tip = rot((18, 68), (hx, hy), angle)
        d.polygon([(hx, hy - 4), (14, 64), tip, (hx - 6, hy + 10)], fill=C("#3a0c10"))
        mid = rot((40, 70), (hx, hy), angle * 0.5)
        d.polygon([(hx - 2, hy - 2), (52, 64), (mid[0] + 8, mid[1]), (hx - 8, hy + 8)], fill=C("#8a1a14"))
        d.ellipse([hx - 30, hy - 4, hx - 4, hy + 10], fill=C(HOT))
        d.ellipse([hx - 24, hy, hx - 10, hy + 6], fill=C("#ffd27a"))
        jaw = jaw.rotate(angle, resample=Image.NEAREST, center=(hx, hy))
    im.alpha_composite(jaw)
    rim(im, lit(BONE, 0.3), -1, -1)
    return outlined(im)


def rot(p, c, deg):
    """A point turned about c, as PIL turns a picture (anticlockwise on the screen, for degrees above 0)."""
    a = math.radians(deg)
    x, y = p[0] - c[0], p[1] - c[1]
    return (c[0] + x * math.cos(a) + y * math.sin(a), c[1] - x * math.sin(a) + y * math.cos(a))


def vert():
    """A knuckle of its neck: a round bone with a spike on its back."""
    im = new(26, 26)
    d = ImageDraw.Draw(im)
    d.polygon([(9, 10), (17, 10), (19, 1)], fill=C(BONE_D))
    d.ellipse([3, 8, 23, 22], fill=C(BONE_D))
    d.ellipse([5, 9, 21, 19], fill=C(BONE))
    d.line([(8, 14), (18, 14)], fill=C(BONE_D))
    rim(im, lit(BONE, 0.3), -1, -1)
    return outlined(im)


def body():
    """Its ribcage and spine: the wall on the right. Its spine comes down from off the view in a hump of knuckles, ribs hang from it to the
    ground (the far ones darker), its shoulder blade and upper arm reach down to the elbow, and inside the ribs it is dark."""
    w, h = 214, 296
    im = new(w, h)
    d = ImageDraw.Draw(im)
    ox, oy = OFFSET["BODY"]
    at = lambda x, y: (x - ox, y - oy)          # the dragon's space to this picture's
    spine = quad(at(14, -178), at(80, -262), at(190, -214), 30)
    #  the dark inside, behind its ribs: from its spine down to the ground, its front the first of the near ribs
    x7, y7 = spine[7]
    first = quad((x7, y7 + 4), (x7 - 96, y7 + 70), (x7 - 40, h - 1))
    d.polygon(spine[7:] + [(w - 1, spine[-1][1]), (w - 1, h - 1)] + first[::-1], fill=C("#3b2d25", 235))
    #  the far ribs
    for n in range(6):
        s = spine[5 + n * 4]
        x, y = s
        foot = (x - 30 - 4 * n, h - 2)
        taper(d, quad((x, y), (x - 70, y + 80), foot), BONE_DD, 7, 4)
    #  its upper arm, from the shoulder down to the elbow (where the claw takes over)
    sx, sy = at(42, -170)
    ex, ey = at(-12, -112)
    bone_shape(d, (sx, sy), (ex, ey), 11, BONE_D, 7)
    bone_shape(d, (sx - 1, sy - 2), (ex - 1, ey - 2), 7, BONE, 5)
    #  the shoulder blade
    d.polygon([at(20, -196), at(62, -214), at(70, -170), at(40, -150)], fill=C(BONE_D))
    d.polygon([at(26, -194), at(60, -208), at(64, -174), at(42, -158)], fill=C(BONE))
    #  the spine: knuckles, each with its spike
    for i in range(0, len(spine), 3):
        x, y = spine[i]
        d.polygon([(x - 5, y), (x + 5, y), (x + 3, y - 16 - 4 * math.sin(i))], fill=C(BONE_D))
        d.ellipse([x - 10, y - 8, x + 10, y + 8], fill=C(BONE_D))
        d.ellipse([x - 8, y - 7, x + 8, y + 5], fill=C(BONE))
    #  the near ribs, curving out towards Peek and down into the ground
    for n in range(5):
        x, y = spine[7 + n * 4]
        foot = (x - 40 - 6 * n, h - 1)
        pts = quad((x, y + 4), (x - 96 + 6 * n, y + 70), foot)
        taper(d, pts, BONE_D, 10, 6)
        taper(d, [(px - 1, py - 1) for px, py in pts], BONE, 6, 3)
    rim(im, lit(BONE, 0.35), -1, -1)
    return outlined(im)


def wing(beat):
    """A wing, raised over its back: the arm of it up from the shoulder to the wrist, and four long finger bones fanned up and back from
    there, with rags of skin between them, torn and scalloped."""
    w, h = 262, 210
    im = new(w, h)
    d = ImageDraw.Draw(im)
    sx, sy = SHOULDER
    elbow = (198, 128)
    wrist = (142, 64)
    tips = [(46, 34), (104, 2), (178, 4), (252, 50)]
    rag, rag_l = "#5b4744", "#7a625a"
    #  the skin: from each finger to the next, out to two thirds of their length, its edge curving back in towards the wrist; the last
    #  piece reaches back to the shoulder
    def web(a, b, k=0.92, sag=0.45):
        pa = (wrist[0] + (a[0] - wrist[0]) * k, wrist[1] + (a[1] - wrist[1]) * k)
        pb = (wrist[0] + (b[0] - wrist[0]) * k, wrist[1] + (b[1] - wrist[1]) * k)
        mid = ((pa[0] + pb[0]) / 2, (pa[1] + pb[1]) / 2)
        pull = (mid[0] + (wrist[0] - mid[0]) * (1 - sag) * 0.5, mid[1] + (wrist[1] - mid[1]) * (1 - sag) * 0.5)
        edge = quad(pa, pull, pb, 10)
        d.polygon([wrist] + edge, fill=C(rag, 225))
        for i in (3, 7):
            x, y = edge[i]
            d.polygon([(x - 3, y), (x + 3, y), ((x + wrist[0]) / 2 * 0.15 + x * 0.85, (y + wrist[1]) / 2 * 0.15 + y * 0.85)], fill=(0, 0, 0, 0))
        for i in (2, 5, 8):
            x, y = edge[i]
            d.line([(x, y), (x + (wrist[0] - x) * 0.4, y + (wrist[1] - y) * 0.4)], fill=C(rag_l, 225))
    for a, b in zip(tips, tips[1:]):
        web(a, b)
    last = (wrist[0] + (tips[3][0] - wrist[0]) * 0.92, wrist[1] + (tips[3][1] - wrist[1]) * 0.92)
    d.polygon([wrist, last] + quad(last, (214, 122), (sx - 4, sy - 8), 8)[1:] + [elbow], fill=C(rag, 225))
    #  the arm
    bone_shape(d, (sx, sy), elbow, 10, BONE_D, 6)
    bone_shape(d, elbow, wrist, 8, BONE_D, 5)
    taper(d, [(sx - 1, sy - 1), (elbow[0] - 1, elbow[1] - 1)], BONE, 6, 4)
    taper(d, [(elbow[0] - 1, elbow[1] - 1), (wrist[0] - 1, wrist[1] - 1)], BONE, 4, 3)
    #  the fingers, each in two lengths with a knuckle between, and a hooked claw at the wrist
    for t in tips:
        mid = ((wrist[0] + t[0]) / 2, (wrist[1] + t[1]) / 2)
        taper(d, [wrist, mid], BONE_D, 6, 4)
        taper(d, [mid, t], BONE_D, 4, 2)
        taper(d, [(wrist[0] - 1, wrist[1] - 1), (mid[0] - 1, mid[1] - 1)], BONE, 3, 2)
        taper(d, [(mid[0] - 1, mid[1] - 1), (t[0] - 1, t[1] - 1)], BONE, 2, 1)
        d.ellipse([mid[0] - 3, mid[1] - 3, mid[0] + 3, mid[1] + 3], fill=C(BONE))
    d.ellipse([wrist[0] - 6, wrist[1] - 6, wrist[0] + 6, wrist[1] + 6], fill=C(BONE))
    d.polygon([(wrist[0] - 4, wrist[1] - 2), (wrist[0] + 2, wrist[1] - 6), (wrist[0] - 14, wrist[1] - 12)], fill=C("#f6efdc"))
    rim(im, lit(BONE, 0.3), -1, -1)
    im = outlined(im)
    if beat:
        im = im.rotate(beat, resample=Image.NEAREST, center=(sx, sy))
    return im


def claw(up):
    """Its forearm and claw: two bones down from the elbow to the wrist, and three hooked talons on the ground, pointing at Peek.
    Raised `up` degrees about the elbow."""
    w, h = 140, 150
    im = new(w, h)
    d = ImageDraw.Draw(im)
    ex, ey = ELBOW
    wx, wy = 52, 104
    bone_shape(d, (ex, ey), (wx, wy), 9, BONE_D, 6)
    bone_shape(d, (ex + 6, ey + 2), (wx + 8, wy - 2), 6, BONE_D, 4)
    taper(d, [(ex - 1, ey - 1), (wx - 1, wy - 1)], BONE, 5, 4)
    #  the hand: knuckles, then three talons reaching left and hooked down, the last one back
    d.ellipse([wx - 12, wy - 6, wx + 12, wy + 12], fill=C(BONE_D))
    d.ellipse([wx - 10, wy - 6, wx + 8, wy + 8], fill=C(BONE))
    for n, (tx, ty) in enumerate(((10, 128), (22, 131), (36, 132))):
        k1 = (wx - 8 - 6 * n, wy + 6 + 2 * n)
        k2 = ((k1[0] + tx) / 2, (k1[1] + ty) / 2 - 6)
        taper(d, [k1, k2], BONE_D, 6, 5)
        taper(d, [(k1[0] - 1, k1[1] - 1), (k2[0] - 1, k2[1] - 1)], BONE, 3, 3)
        d.polygon([(k2[0] + 2, k2[1] - 3), (k2[0] - 2, k2[1] + 4), (tx - 8, ty), (tx - 12, ty + 1), (tx - 6, ty - 3)], fill=C("#f6efdc"))
    d.polygon([(wx + 8, wy + 8), (wx + 14, wy + 10), (wx + 22, wy + 26), (wx + 14, wy + 22)], fill=C("#f6efdc"))
    rim(im, lit(BONE, 0.3), -1, -1)
    im = outlined(im)
    if up:
        im = im.rotate(-up, resample=Image.NEAREST, center=(ex, ey))
    return im


def thrown(turn, size=22, frame=26, grip=False):
    """A bone, `turn` degrees round: what it spits (its middle in the middle of the picture), or the one Peek swings (`grip`: one end in the
    middle, the bone reaching out from it; 0 degrees is straight up)."""
    im = new(frame, frame)
    d = ImageDraw.Draw(im)
    a = math.radians(turn)
    ux, uy = math.sin(a), -math.cos(a)
    c = frame / 2 - 0.5
    if grip:
        p0, p1 = (c - ux * 3, c - uy * 3), (c + ux * size, c + uy * size)
    else:
        p0, p1 = (c - ux * size / 2, c - uy * size / 2), (c + ux * size / 2, c + uy * size / 2)
    bone_shape(d, p0, p1, 4, BONE_D, 3)
    bone_shape(d, (p0[0] - 0.5, p0[1] - 0.5), (p1[0] - 0.5, p1[1] - 0.5), 2, BONE, 2)
    return outlined(im)


def spikes(rise):
    """What its slam sends along the ground: three spikes of bone out of the earth, `rise` of the way up."""
    im = new(40, 40)
    d = ImageDraw.Draw(im)
    for x, h in ((10, 22), (20, 32), (31, 18)):
        hh = round(h * rise)
        if hh < 2:
            continue
        d.polygon([(x - 6, 39), (x + 6, 39), (x + 1, 39 - hh)], fill=C(BONE_D))
        d.polygon([(x - 4, 39), (x + 1, 39), (x + 1, 39 - hh)], fill=C(BONE))
    d.rectangle([0, 37, 39, 39], fill=C("#8f7f5e"))
    for x in range(2, 40, 7):
        d.ellipse([x - 3, 34, x + 3, 39], fill=C("#a8997c"))
    return outlined(im)


def pile(sk):
    """What is left: a heap of its bones, ribs sticking up out of it, and its skull on top, fallen on its side."""
    w, h = 300, 100
    im = new(w, h)
    d = ImageDraw.Draw(im)
    d.polygon([(10, 99), (60, 70), (130, 58), (200, 62), (270, 74), (299, 99)], fill=C(BONE_DD))
    for n in range(26):
        x = 26 + (n * 37) % 250
        y = 70 + (n * 13) % 26
        a = (n * 47) % 180
        ux, uy = math.cos(math.radians(a)) * 9, math.sin(math.radians(a)) * 9
        bone_shape(d, (x - ux, y - uy), (x + ux, y + uy), 4, BONE if n % 3 else BONE_D, 3)
    for n in range(4):
        x = 170 + n * 26
        taper(d, quad((x, 96), (x - 30, 40), (x - 8, 10 + 8 * n)), BONE_D, 8, 3)
    rim(im, lit(BONE, 0.3), -1, -1)
    im = outlined(im)
    s = sk.rotate(-12, resample=Image.NEAREST, expand=True)
    im.alpha_composite(s, (40, -6 + 100 - s.height + 10) if s.height < 110 else (40, 0))
    return im


def everything():
    sk = skull()
    jaws = [jaw(a) for a in JAW_OPEN]
    bod = body()
    claws = [claw(u) for u in CLAW_UP]
    return {
        "D_BODY": [bod, white(bod)],
        "D_WING": [wing(b) for b in WING_BEAT],
        "D_VERT": [vert(), white(vert())],
        "D_SKULL": [sk, white(sk)],
        "D_JAW": jaws + [white(j) for j in jaws],
        "D_CLAW": claws + [white(c) for c in claws],
        "D_BONE": [thrown(t * 22.5) for t in range(8)],
        "D_CLUB": [thrown(t * 22.5, 20, 48, True) for t in range(16)],
        "D_SPIKES": [spikes(r) for r in (0.45, 0.8, 1.0)],
        "D_PILE": [pile(sk)],
    }


if __name__ == "__main__":
    #  a look at it, put together as the game puts it: python3 make_dragon.py out.png
    import sys
    parts = everything()
    scene = Image.new("RGBA", (520, 420), C("#cdb083"))
    O = (330, 380)
    put = lambda im, name: scene.alpha_composite(im, (O[0] + OFFSET[name][0], O[1] + OFFSET[name][1]))
    put(parts["D_WING"][0], "WING")
    put(parts["D_BODY"][0], "BODY")
    for i in range(5):
        t = i / 4
        x, y = quad((40, -160), (20, -200), (-6, -214), 4)[i]
        scene.alpha_composite(parts["D_VERT"][0], (O[0] + round(x) - 13, O[1] + round(y) - 13))
    put(parts["D_CLAW"][0], "CLAW")
    put(parts["D_JAW"][int(sys.argv[2]) if len(sys.argv) > 2 else 2], "JAW")
    put(parts["D_SKULL"][0], "SKULL")
    for i, b in enumerate(parts["D_BONE"]):
        scene.alpha_composite(b, (10 + i * 28, 10))
    for i, b in enumerate(parts["D_CLUB"][:8]):
        scene.alpha_composite(b, (10 + i * 50, 300))
    for i, b in enumerate(parts["D_SPIKES"]):
        scene.alpha_composite(b, (10 + i * 44, 370))
    scene.alpha_composite(parts["D_PILE"][0], (150, 300)) if len(sys.argv) > 3 else None
    scene = scene.resize((scene.width * 2, scene.height * 2), Image.NEAREST)
    scene.save(sys.argv[1] if len(sys.argv) > 1 else "dragon.png")
