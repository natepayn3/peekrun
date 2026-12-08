"""The Bone Dragon's fire, as pixel art that moves: the flame in its eye, the ball of fire that gathers in its mouth, its fireballs, the lava
they leave (the splash, the pool, the pool going cold), where one is about to come down, and what a blow looks like (a crack of light where
a bone is hit back, a burst of fire where one lands in its mouth), with smoke, dust and a soft light to lay under any of it.
make_dragon.py hands these on with the rest of the dragon.

None of it is drawn by hand. Each picture is a field of heat worked out for every pixel (a shape, hot in the middle, with rolling noise
laid over it), and the heat is then cut into a few flat colours, dark red at the edge to pale yellow in the middle: no smoothing, so it
sits with the rest of the pixel art. What loops (a flame, a fireball, the lava) loops because the noise it is made with comes round again:
each picture is the same noise slid a little further along.
"""
import math

import numpy as np
from PIL import Image, ImageDraw

#  heat, cold to hot; smoke and dust, dark to light
FIRE = ["#6a1408", "#b8240a", "#f04a0e", "#ff8a1c", "#ffc93c", "#fff3b4"]
SMOKE = ["#2e2422", "#4a3c38", "#6a5a52", "#8a7a70"]
DUST = ["#8f7f5e", "#b8a682", "#d8c8a4", "#efe4c8"]
ROCK = ["#1c0f0c", "#2e1812", "#45251a"]
CUTS = (0.1, 0.24, 0.42, 0.6, 0.8, 1.02)

BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16.0


def rgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def smooth(t):
    return t * t * (3 - 2 * t)


def grid_noise(h, w, cell, rng, loop_y=False, loop_x=False):
    """Soft noise, 0 to 1, with a lump every `cell` pixels; it comes round again down (or across) if asked."""
    gh, gw = math.ceil(h / cell), math.ceil(w / cell)
    g = rng.random((gh + 1, gw + 1))
    if loop_y:
        g[gh, :] = g[0, :]
    if loop_x:
        g[:, gw] = g[:, 0]
    ys, xs = np.arange(h) / cell, np.arange(w) / cell
    y0, x0 = np.floor(ys).astype(int), np.floor(xs).astype(int)
    fy, fx = smooth(ys - y0)[:, None], smooth(xs - x0)[None, :]
    a, b = g[y0][:, x0], g[y0][:, x0 + 1]
    c, d = g[y0 + 1][:, x0], g[y0 + 1][:, x0 + 1]
    return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy


def noise(h, w, seed, cells=(8, 4, 2), loop_y=False, loop_x=False):
    """Rolling noise, about -1 to 1: big lumps with smaller ones on them."""
    rng = np.random.default_rng(seed)
    out, tot = np.zeros((h, w)), 0.0
    for i, cell in enumerate(cells):
        k = 0.5 ** i
        out += k * (grid_noise(h, w, cell, rng, loop_y, loop_x) - 0.5) * 2
        tot += k
    return out / tot * 1.6


def paint(heat, ramp=FIRE, cuts=CUTS):
    """A field of heat as a picture: each pixel the colour of its heat, and nothing where it is cold."""
    idx = np.digitize(heat, cuts)
    out = np.zeros(heat.shape + (4,), np.uint8)
    cols = np.array([rgb(c) for c in ramp], np.uint8)
    m = idx > 0
    out[m, :3] = cols[np.clip(idx[m] - 1, 0, len(ramp) - 1)]
    out[m, 3] = 255
    return Image.fromarray(out, "RGBA").copy()


def grid(h, w):
    yy, xx = np.mgrid[0:h, 0:w]
    return yy, xx


# ── fire ──

def flames(w, h, n=8, seed=1, lean=0.0, thin=1.0, tall=1.0):
    """A flame standing on the bottom of its picture, `n` pictures of it that come round: it licks upward and sways."""
    period = 48
    nz = noise(period, w, seed, loop_y=True)
    yy, xx = grid(h, w)
    v = (h - 1 - yy) / h
    out = []
    for f in range(n):
        roll = nz[(yy + round(f * period / n)) % period, xx]
        sway = 0.2 * np.sin(2 * math.pi * f / n + v * 4.0) * v
        u = (xx - (w - 1) / 2) / (w / 2) - sway - lean * v
        heat = 1.22 - 1.3 * v / tall - u * u * (1.3 + 2.4 * v) * thin + roll * (0.16 + 0.5 * v)
        heat -= np.clip(0.12 - v, 0, 1) * 5 * u * u            # a rounded foot
        out.append(paint(heat))
    return out


def eye(w, h, n=8, seed=5, big=False):
    """The coal in its eye socket: an ember with a slit down it, like a reptile's eye, and fire streaming up and back off it. The coal is
    in the same place in every picture: `EYE_AT` (or `EYE_BIG_AT`) from the picture's corner."""
    period = 48
    nz = noise(period, w, seed, loop_y=True)
    yy, xx = grid(h, w)
    r = 10.5 if big else 8.5
    cx, cy = (EYE_BIG_AT if big else EYE_AT)
    out = []
    for f in range(n):
        roll = nz[(yy + round(f * period / n)) % period, xx]
        up = np.clip((cy - yy) / (cy + 2), 0, 1)               # how far above the coal
        sway = 2.0 * np.sin(2 * math.pi * f / n + up * 5.0) * up
        dx = xx - cx - sway - up * (9 if big else 6)           # it streams back, to the right
        wide = r * (1.05 - 0.8 * up)
        plume = 1.12 - 1.18 * up - (dx / np.maximum(wide, 1.5)) ** 2 + roll * (0.12 + 0.6 * up)
        plume[yy > cy] = -9
        d2 = ((xx - cx) ** 2 + ((yy - cy) * 1.08) ** 2) / (r * r)
        coal = 1.34 - d2 * 1.25 + roll * 0.1
        im = paint(np.maximum(plume, coal))
        #  the slit: dark, a little wider in the middle, with a hot edge
        px = im.load()
        for y in range(-int(r * 0.72), int(r * 0.72) + 1):
            half = 1 if abs(y) < r * 0.34 else 0
            for x in range(-half, half + 1):
                px[int(cx) + x, int(cy) + y] = rgb("#2a0806") + (255,)
        out.append(im)
    return out


EYE_SIZE, EYE_AT = (44, 60), (18, 46)
EYE_BIG_SIZE, EYE_BIG_AT = (60, 84), (23, 68)


def orb(size, n=6, seed=9):
    """The fire that gathers in its mouth: a ball of it, roiling, tongues of flame all round."""
    period = 32
    nz = noise(size, period, seed, cells=(8, 4, 2), loop_x=True)
    yy, xx = grid(size, size)
    c = (size - 1) / 2
    ang = np.arctan2(yy - c, xx - c)
    d = np.hypot(xx - c, yy - c) / (size * 0.5)
    out = []
    for f in range(n):
        #  the noise goes round it and out from it: read by the angle and the distance
        a = ((ang / (2 * math.pi) + 0.5) * period * 2).astype(int) % period
        rr = (d * size * 0.9 - f * size / n).astype(int) % size
        roll = nz[rr, a]
        heat = 1.02 - d * d * 1.5 + roll * (0.22 + 0.5 * d)
        out.append(paint(heat))
    return out


def fireball(n=6, seed=21, w=64, h=36):
    """A fireball flying left: its head, white hot, and a tail of flame streaming out behind it."""
    period = 48
    nz = noise(h, period, seed, loop_x=True)
    yy, xx = grid(h, w)
    cx, cy, r = 14.0, h / 2 - 0.5, 11.0
    out = []
    for f in range(n):
        roll = nz[yy, (xx - round(f * period / n)) % period]
        dx, dy = xx - cx, yy - cy
        head = 1.32 - (dx * dx + dy * dy) / (r * r) * 1.05
        t = np.clip(dx / (w - cx - 3), 0, 1)
        rad = r * (1 - 0.78 * t)
        wob = 2.2 * np.sin(2 * math.pi * f / n - t * 7) * t
        tail = 1.05 - 1.12 * t - ((dy - wob) / rad) ** 2 * 0.95
        tail[dx < 0] = -9
        out.append(paint(np.maximum(head, tail) + roll * (0.1 + 0.55 * t)))
    return out


def boom(size, n=8, seed=31):
    """A burst of fire: a white flash, a ball that swells and hollows out, and smoke left where it was."""
    nz, nz2 = noise(size, size, seed), noise(size, size, seed + 1, cells=(6, 3))
    yy, xx = grid(size, size)
    c = (size - 1) / 2
    out = []
    for f in range(n):
        t = f / (n - 1)
        rad = size * 0.47 * (1 - (1 - t) ** 2.4) + size * 0.06
        d = np.hypot(xx - c, yy - c) / rad
        heat = 1.55 * (1 - t) ** 0.7 + 0.2 - d * d * 1.25 + nz * (0.15 + 0.5 * t)
        heat -= np.clip((t - 0.22) * 3.0 - d * 1.5 + nz2 * 0.5, 0, 3)          # it hollows out from the middle
        im = paint(heat)
        if t > 0.3:
            smoke = 1.0 - d * d * 1.1 - abs(t - 0.65) * 1.9 + nz2 * 0.55
            sm = paint(smoke, SMOKE, (0.2, 0.45, 0.7, 0.95))
            sm.alpha_composite(im)
            im = sm
        out.append(im)
    return out


# ── lava ──

POOL_W, POOL_H = 52, 16


def pool_parts(rx, ry):
    yy, xx = grid(POOL_H, POOL_W)
    cx, cy = (POOL_W - 1) / 2, 7.5
    e = lambda ax, ay: ((xx - cx) / ax) ** 2 + ((yy - cy) / ay) ** 2
    return e(rx, ry), e(rx + 1.5, ry + 1.2) < 1, e(rx + 3.2, ry + 2.2) < 1


def pool(f, n=8, grow=1.0, cold=0.0, seed=41):
    """A pool of lava let into the ground: a scorched rim, and the lava drifting across it, a darker crust on it in rafts and bright veins
    between them; bubbles swell and burst. `grow`: how much of its size it has got to; `cold`: how far it has gone to black rock."""
    period = 32
    nz = noise(POOL_H * 2, period, seed, cells=(8, 4), loop_x=True)
    yy, xx = grid(POOL_H, POOL_W)
    e, inner, outer = pool_parts(22.0 * grow, 5.4 * (0.5 + 0.5 * grow))
    roll = nz[yy * 2, (xx + round(f * period / n)) % period]
    out = np.zeros((POOL_H, POOL_W, 4), np.uint8)
    out[outer] = rgb(ROCK[0]) + (255,)
    out[inner] = rgb(ROCK[1]) + (255,)
    body = e < 1
    heat = 0.58 + 0.5 * roll - 0.42 * np.clip(e - 0.5, 0, 1) - cold * 1.1
    ramp = [ROCK[1], ROCK[2], "#7a1a0a", FIRE[1], FIRE[2], FIRE[3], FIRE[4], FIRE[5]]
    idx = np.clip(np.digitize(heat, (-0.55, -0.3, -0.05, 0.22, 0.5, 0.78, 1.0)), 0, len(ramp) - 1)
    cols = np.array([rgb(c) for c in ramp], np.uint8)
    out[body, :3] = cols[idx[body]]
    #  the lip of the ground along its near edge catches the light of it
    lip = inner & ~body & (yy > 7.5)
    out[lip, :3] = rgb(ROCK[2]) if cold < 0.5 else rgb(ROCK[1])
    im = Image.fromarray(out, "RGBA")
    if cold == 0 and grow == 1.0:
        d = ImageDraw.Draw(im)
        for bx, by, at in ((15, 8, 1), (36, 6, 5), (26, 9, 3)):
            k = (f - at) % n
            if k == 0:
                d.point((bx, by), fill=rgb(FIRE[5]) + (255,))
            elif k == 1:
                d.rectangle([bx - 1, by - 1, bx, by], fill=rgb(FIRE[5]) + (255,))
            elif k == 2:
                d.ellipse([bx - 2, by - 2, bx + 1, by + 1], outline=rgb(FIRE[5]) + (255,), fill=rgb(FIRE[3]) + (255,))
            elif k == 3:
                for ox, oy in ((-3, -2), (2, -2), (-2, 1), (1, 1)):
                    d.point((bx + ox, by + oy), fill=rgb(FIRE[4]) + (255,))
    return im


def splash(n=6, w=76, h=58, seed=51):
    """A fireball come down: a dome of fire that bursts up and thins, and a crown of drops of lava thrown out of it."""
    rng = np.random.default_rng(seed)
    nz = noise(h, w, seed, cells=(6, 3))
    yy, xx = grid(h, w)
    ox, oy = (w - 1) / 2, h - 4.0
    drops = [(math.radians(-168 + 156 * (i + 0.5) / 11 + rng.uniform(-5, 5)), rng.uniform(95, 160), rng.uniform(3.2, 5.0)) for i in range(11)]
    out = []
    for f in range(n):
        t = (f + 0.4) / n
        s = t * 0.42
        heat = np.full((h, w), -9.0)
        d = np.hypot(xx - ox, (yy - oy) * (1.0 - 0.3 * t)) / (9 + 24 * (1 - (1 - t) ** 2))
        dome = 1.4 * (1 - t) ** 0.8 - d * d * 1.2 + nz * (0.2 + 0.5 * t) - np.clip((t - 0.25) * 2.6 - d * 1.2, 0, 3)
        dome[yy > oy] = -9
        heat = np.maximum(heat, dome)
        for a, v, r in drops:
            x = ox + math.cos(a) * v * s
            y = oy + math.sin(a) * v * s + 0.5 * 520 * s * s
            rr = r * (1 - 0.45 * t)
            heat = np.maximum(heat, 1.1 - 0.3 * t - ((xx - x) ** 2 + (yy - y) ** 2) / (rr * rr) * 0.85)
        out.append(paint(heat))
    return out


def target(n=4, w=60, h=16):
    """Where a fireball is about to come down: a ring of light on the ground closing in, the ground inside it glowing through a mesh."""
    yy, xx = grid(h, w)
    cx, cy = (w - 1) / 2, (h - 1) / 2
    e = np.sqrt(((xx - cx) / (w / 2 - 1)) ** 2 + ((yy - cy) / (h / 2 - 1)) ** 2)
    bay = np.tile(BAYER, (h // 4 + 1, w // 4 + 1))[:h, :w]
    out = []
    for f in range(n):
        ring = 1.0 - 0.6 * f / n
        out_ = np.zeros((h, w, 4), np.uint8)
        glow = (e < ring) & ((1 - e / ring) * 0.75 + 0.15 > bay)
        out_[glow] = rgb(FIRE[2]) + (150,)
        hot = (e < ring * 0.5) & ((1 - e / (ring * 0.5)) * 0.8 > bay)
        out_[hot] = rgb(FIRE[4]) + (190,)
        band = np.abs(e - ring) < 0.075
        out_[band] = rgb(FIRE[4]) + (255,)
        out_[np.abs(e - ring) < 0.03] = rgb(FIRE[5]) + (255,)
        out.append(Image.fromarray(out_, "RGBA"))
    return out


# ── blows, smoke, dust, light ──

def star(size, n=5):
    """A bone hit back: a crack of light, a star that bursts out white and gold and breaks into rays."""
    out = []
    c = (size - 1) / 2
    for f in range(n):
        im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        d = ImageDraw.Draw(im)
        t = f / (n - 1)
        big = size * (0.2 + 0.29 * (1 - (1 - t) ** 2))

        def pts(r0, r1, turn=0.0, points=8):
            return [(c + math.cos(math.radians(turn + i * 180 / points)) * (r0 if i % 2 == 0 else r1),
                     c + math.sin(math.radians(turn + i * 180 / points)) * (r0 if i % 2 == 0 else r1)) for i in range(points * 2)]
        if f < 3:
            d.polygon(pts(big + 2, big * 0.42 + 2, 22.5), fill=rgb("#c2620a") + (255,))
            d.polygon(pts(big, big * 0.4, 22.5), fill=rgb("#ffd84a") + (255,))
            d.polygon(pts(big * 0.72, big * 0.3, 22.5), fill=rgb("#fff3b4") + (255,))
            d.polygon(pts(big * 0.45, big * 0.2, 22.5), fill=(255, 255, 255, 255))
            if f == 2:
                d.ellipse([c - big * 0.3, c - big * 0.3, c + big * 0.3, c + big * 0.3], fill=(0, 0, 0, 0))
        else:
            for i in range(8):
                a = math.radians(22.5 + i * 45)
                r0, r1 = big * (0.55 if f == 3 else 0.86), big * 1.02
                d.line([(c + math.cos(a) * r0, c + math.sin(a) * r0), (c + math.cos(a) * r1, c + math.sin(a) * r1)],
                       fill=rgb("#ffd84a" if i % 2 else "#fff3b4") + (255,), width=2 if f == 3 else 1)
        out.append(im)
    return out


def puffs(size, n=6, seed=61, ramp=SMOKE):
    """A puff of smoke: it swells, thins and breaks up."""
    nz = noise(size, size, seed, cells=(6, 3))
    yy, xx = grid(size, size)
    c = (size - 1) / 2
    out = []
    for f in range(n):
        t = f / (n - 1)
        rad = size * (0.26 + 0.22 * t)
        d = np.hypot(xx - c, yy - c + t * 2) / rad
        out.append(paint(1.05 - d * d - t * 0.62 + nz * (0.3 + 0.45 * t), ramp, (0.2, 0.45, 0.68, 0.9)))
    return out


def dust(n=6, w=60, h=30, seed=71):
    """Dust thrown along the ground, rolling off to the left (turned round, to the right): three billows of it that swell and thin."""
    nz = noise(h, w, seed, cells=(6, 3))
    yy, xx = grid(h, w)
    out = []
    for f in range(n):
        t = f / (n - 1)
        heat = np.full((h, w), -9.0)
        for i, (x0, r0, far) in enumerate(((w - 14, 13, 24), (w - 18, 10, 36), (w - 10, 9, 10))):
            x = x0 - far * (1 - (1 - t) ** 2)
            r = r0 * (0.6 + 0.6 * t)
            y = h - 1 - r * 0.5
            heat = np.maximum(heat, 1.25 - ((xx - x) ** 2 + ((yy - y) * 1.15) ** 2) / (r * r) - t * 0.75)
        out.append(paint(heat + nz * (0.15 + 0.35 * t), DUST, (0.2, 0.45, 0.7, 0.95)))
    return out


def halo(size):
    """A soft round light, white (the game colours it): bright in the middle and gone at the edge, in steps, each step a mesh of pixels."""
    yy, xx = grid(size, size)
    c = (size - 1) / 2
    a = np.clip(1 - np.hypot(xx - c, yy - c) / (size / 2), 0, 1) ** 1.5
    bay = np.tile(BAYER, (size // 4 + 1, size // 4 + 1))[:size, :size]
    lv = np.floor(a * 4 + bay * 0.95)
    out = np.zeros((size, size, 4), np.uint8)
    out[..., :3] = 255
    out[..., 3] = np.clip(lv * 56, 0, 255)
    return Image.fromarray(out, "RGBA")


def everything():
    return {
        "D_FLAME": flames(26, 40, seed=1),
        "D_FLAME_S": flames(14, 22, seed=2, thin=0.8),
        "D_EYE": eye(*EYE_SIZE, seed=5),
        "D_EYE_BIG": eye(*EYE_BIG_SIZE, seed=6, big=True),
        "D_ORB": orb(52),
        "D_ORB_S": orb(28, seed=10),
        "D_FIREBALL": fireball(),
        "D_BOOM": boom(76),
        "D_BOOM_S": boom(40, n=6, seed=33),
        "D_POOL": [pool(f) for f in range(8)],
        "D_POOL_GROW": [pool(0, grow=g) for g in (0.4, 0.72)],
        "D_POOL_COLD": [pool(2, cold=c) for c in (0.35, 0.7, 1.05)],
        "D_SPLASH": splash(),
        "D_TARGET": target(),
        "D_HIT": star(56),
        "D_SMOKE": puffs(28),
        "D_DUST": dust(),
        "D_HALO": [halo(36), halo(72), halo(144)],
    }


if __name__ == "__main__":
    #  a look at all of it, four times its size: python3 dragon_fx.py out.png
    import sys
    parts = everything()
    wide = max(sum(im.width + 4 for im in ims) for ims in parts.values()) + 4
    tall = sum(max(im.height for im in ims) + 4 for ims in parts.values()) + 4
    sheet = Image.new("RGBA", (wide, tall), (150, 128, 100, 255))
    y = 4
    for ims in parts.values():
        x = 4
        for im in ims:
            sheet.alpha_composite(im, (x, y))
            x += im.width + 4
        y += max(im.height for im in ims) + 4
    sheet.resize((sheet.width * 2, sheet.height * 2), Image.NEAREST).save(sys.argv[1] if len(sys.argv) > 1 else "fx.png")
