"""The Bone Dragon, at the end of the Barrens, as pixel art: the bones of one of the wasteland's giants, got up again. make_world.py hands
these to make_sprites.py with the rest of the world, and src/atlas.rs says where each is.

It faces left, towards Peek, and is its head: a great skull that fills most of the view, resting on the ground, and its lower jaw (both
drawn, plate by plate, in dragon_skull.py; the game turns the skull up and the jaw down about the hinge to open its mouth, and rears the
whole head to slam). Both also come white, for the moment it is hit. Then what it spits (a bone, turning: eight
pictures), the war club Peek swings (sixteen pictures, all the way round), the great spikes its slam sends along the ground (three
pictures, rising), and the heap it falls into.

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

def thrown(turn, size=34, frame=40):
    """A bone it spits, `turn` degrees round (its middle in the middle of the picture): big and heavy, a knuckle at each end."""
    im = new(frame, frame)
    d = ImageDraw.Draw(im)
    a = math.radians(turn)
    ux, uy = math.sin(a), -math.cos(a)
    c = frame / 2 - 0.5
    p0, p1 = (c - ux * size / 2, c - uy * size / 2), (c + ux * size / 2, c + uy * size / 2)
    bone_shape(d, p0, p1, 6, BONE_D, 4.5)
    bone_shape(d, (p0[0] - 0.5, p0[1] - 0.5), (p1[0] - 0.5, p1[1] - 0.5), 3, BONE, 3)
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
    s = sk.crop(sk.getbbox())
    s = s.resize((round(s.width * 0.42), round(s.height * 0.42)), Image.NEAREST).rotate(-10, resample=Image.NEAREST, expand=True)
    top = max(0, 74 - s.height)
    im.alpha_composite(s.crop((0, 0, min(s.width, w - 30), min(s.height, h - top))), (30, top))
    return im


def everything():
    import dragon_skull as ds
    sk, jw, cl = ds.skull(), ds.jaw(), ds.claw()
    return {
        "D_SKULL": [sk, white(sk)],
        "D_JAW": [jw, white(jw)],
        "D_CLAW": [cl, white(cl)],
        "D_BONE": [thrown(t * 22.5) for t in range(8)],
        "D_CLUB": [club(t * 22.5) for t in range(16)],
        "D_SPIKES": [ds.spikes(r) for r in (0.45, 0.8, 1.0)],
        "D_PILE": [pile(sk)],
    }


if __name__ == "__main__":
    #  a look at it, put together as the game puts it, mouth shut: python3 make_dragon.py out.png
    import sys
    parts = everything()
    scene = Image.new("RGBA", (700, 420), C("#cdb083"))
    O = (500, 400)
    put = lambda im, name: scene.alpha_composite(im, (O[0] + OFFSET[name][0], O[1] + OFFSET[name][1]))
    put(parts["D_JAW"][0], "JAW")
    put(parts["D_SKULL"][0], "SKULL")
    for i, b in enumerate(parts["D_BONE"]):
        scene.alpha_composite(b, (10 + i * 42, 10))
    for i, b in enumerate(parts["D_SPIKES"]):
        scene.alpha_composite(b, (10 + i * 80, 320))
    if len(sys.argv) > 2:
        scene.alpha_composite(parts["D_PILE"][0], (60, 200))
    scene = scene.resize((scene.width * 2, scene.height * 2), Image.NEAREST)
    scene.save(sys.argv[1] if len(sys.argv) > 1 else "dragon.png")
