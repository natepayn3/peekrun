"""A pen for the two who run (heroes.py): every pose is drawn whole, big, in flat colours with coloured lines, and brought down to pixels so that
each pixel is one of those colours and a line stays a line. Needs pycairo and numpy. x goes right, y goes UP from the ground."""
import math
import cairo
import numpy as np
from PIL import Image

SS = 8                                     # how many times bigger it is drawn


def rgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def lerp(a, b, t):
    return a + (b - a) * t


def curve(pts, closed=True):
    """A smooth line through the points as Bezier pieces; a point with a third thing in it is a corner."""
    n = len(pts)
    P = [(p[0], p[1]) for p in pts]
    corner = [len(p) > 2 for p in pts]
    out = []
    for i in range(n if closed else n - 1):
        a, b = P[i], P[(i + 1) % n]
        z, c = P[(i - 1) % n] if closed or i > 0 else a, P[(i + 2) % n] if closed or i + 2 < n else b
        d = math.dist(a, b)

        def tang(p, q, r):                  # at q, coming from p, going to r: along p-r, as long as fits this piece
            L = math.dist(p, r) or 1
            return ((r[0] - p[0]) / L * d / 3, (r[1] - p[1]) / L * d / 3)
        t0 = tang(z, a, b) if not corner[i] else ((b[0] - a[0]) / 3, (b[1] - a[1]) / 3)
        t1 = tang(a, b, c) if not corner[(i + 1) % n] else ((b[0] - a[0]) / 3, (b[1] - a[1]) / 3)
        #  (out of a corner it still bends towards where it is going)
        if corner[i] and not corner[(i + 1) % n]:
            t0 = ((b[0] - t1[0] - a[0]) * 0.5, (b[1] - t1[1] - a[1]) * 0.5)
        if corner[(i + 1) % n] and not corner[i]:
            t1 = ((b[0] - a[0] - t0[0]) * 0.5, (b[1] - a[1] - t0[1]) * 0.5)
        out.append((a, (a[0] + t0[0], a[1] + t0[1]), (b[0] - t1[0], b[1] - t1[1]), b))
    return out


def along(pts, steps=10):
    """The points of a smooth open line through pts (each (x, y, r)): r goes with them."""
    seg = curve([(p[0], p[1]) for p in pts], closed=False)
    out = []
    for i, (a, b, c, d) in enumerate(seg):
        for s in range(steps + (i == len(seg) - 1)):
            t = s / steps
            u = 1 - t
            out.append((u**3 * a[0] + 3 * u * u * t * b[0] + 3 * u * t * t * c[0] + t**3 * d[0], u**3 * a[1] + 3 * u * u * t * b[1] + 3 * u * t * t * c[1] + t**3 * d[1], lerp(pts[i][2], pts[i + 1][2], t)))
    return out


class Pen:
    def __init__(self, w, h, foot):
        """w by h pixels; `foot` is where (0, 0), the ground under her, is in it."""
        self.w, self.h, self.foot = w, h, foot
        self.s = cairo.ImageSurface(cairo.FORMAT_ARGB32, w * SS, h * SS)
        self.c = cairo.Context(self.s)
        self.c.set_antialias(cairo.ANTIALIAS_NONE)
        self.c.scale(SS, SS)
        self.c.translate(foot[0], foot[1])
        self.c.scale(1, -1)
        self.c.set_line_join(cairo.LINE_JOIN_ROUND)
        self.c.set_line_cap(cairo.LINE_CAP_ROUND)
        self.stamps = []
        self.lines = set()
        self.f = lambda x, y: (x, y)        # where a point is put (the head's tilt, the hair's sway)

    def ink(self, col):
        r, g, b = rgb(col)
        self.c.set_source_rgb(r / 255, g / 255, b / 255)

    def path(self, pts, closed=True):
        q = [self.f(p[0], p[1]) + tuple(p[2:]) for p in pts]
        c = self.c
        c.new_path()
        for i, (a, b, cc, d) in enumerate(curve(q, closed)):
            if i == 0:
                c.move_to(*a)
            c.curve_to(*b, *cc, *d)
        if closed:
            c.close_path()

    def shape(self, pts, fill, line=None, shade=(), width=1.15):
        """A filled shape; `shade`: (points, colour) laid inside it; its line last."""
        c = self.c
        self.path(pts)
        self.ink(fill)
        c.fill()
        if shade:
            c.save()
            self.path(pts)
            c.clip()
            for spts, col in shade:
                self.path(spts)
                self.ink(col)
                c.fill()
            c.restore()
        if line:
            self.lines.add(rgb(line))
            self.path(pts)
            self.ink(line)
            c.set_line_width(width)
            c.stroke()

    def line(self, pts, col, width=1.0):
        self.lines.add(rgb(col))
        self.path(pts, closed=False)
        self.ink(col)
        self.c.set_line_width(width)
        self.c.stroke()

    def limb(self, pts, fill, line=None, shade=None, side=0.45, width=1.15, flat=False):
        """A soft tube through pts (x, y, half its width); `shade`, a colour down one side of it (side > 0 its right as it goes)."""
        q = along([self.f(p[0], p[1]) + (p[2],) for p in pts])
        L, R, M = [], [], []
        for i, (x, y, r) in enumerate(q):
            a, b = q[max(i - 1, 0)], q[min(i + 1, len(q) - 1)]
            d = math.dist(a[:2], b[:2]) or 1
            nx, ny = (b[1] - a[1]) / d, -(b[0] - a[0]) / d
            L.append((x - nx * r, y - ny * r))
            R.append((x + nx * r, y + ny * r))
            M.append((x + nx * r * (1 - 2 * abs(side)) * (1 if side > 0 else -1), y + ny * r * (1 - 2 * abs(side)) * (1 if side > 0 else -1)))
        c = self.c

        def outline():
            c.new_path()
            c.move_to(*L[0])
            for p in L[1:]:
                c.line_to(*p)
            if not flat and q[-1][2] > 0.4:
                e = q[-1]
                a = math.atan2(L[-1][1] - e[1], L[-1][0] - e[0])
                for i in range(1, 8):
                    c.line_to(e[0] + e[2] * math.cos(a - math.pi * i / 8), e[1] + e[2] * math.sin(a - math.pi * i / 8))
            for p in reversed(R):
                c.line_to(*p)
            c.close_path()
        outline()
        self.ink(fill)
        c.fill()
        if shade:
            c.save()
            outline()
            c.clip()
            c.new_path()
            edge = R if side > 0 else L
            c.move_to(*M[0])
            for p in M[1:]:
                c.line_to(*p)
            far = q[-1]
            c.line_to(far[0] + (edge[-1][0] - far[0]) * 3, far[1] + (edge[-1][1] - far[1]) * 3)
            for (x, y), m in zip(reversed(edge), reversed(q)):
                c.line_to(m[0] + (x - m[0]) * 2, m[1] + (y - m[1]) * 2)
            c.close_path()
            self.ink(shade)
            c.fill()
            c.restore()
        if line:
            self.lines.add(rgb(line))
            outline()
            self.ink(line)
            c.set_line_width(width)
            c.stroke()

    def dot(self, x, y, r, fill, line=None, ry=None, width=1.1):
        n = 12
        self.shape([(x + r * math.cos(i * 2 * math.pi / n), y + (ry or r) * math.sin(i * 2 * math.pi / n)) for i in range(n)], fill, line, width=width)

    def stamp(self, x, y, rows, key):
        """Pixels put by hand, over everything: (x, y) is where the middle of the picture goes."""
        x, y = self.c.user_to_device(*self.f(x, y))      # (wherever the pen itself has been turned to)
        x, y = x / SS, y / SS
        self.stamps.append((x, y, rows, key))

    def done(self, outline="#2a1236", heavy=1.7):
        """Down to pixels: each the colour there is most of in it, a line's colour counting for more; then the dark line round it all."""
        self.s.flush()
        a = np.ndarray((self.h * SS, self.w * SS, 4), np.uint8, self.s.get_data(), strides=(self.s.get_stride(), 4, 1)).copy()
        code = (a[..., 2].astype(np.int32) << 16) | (a[..., 1].astype(np.int32) << 8) | a[..., 0]
        code[a[..., 3] < 128] = -1
        cols = np.unique(code)
        best = np.full((self.h, self.w), -1.0)
        out = np.full((self.h, self.w), -1, np.int32)
        for col in cols:
            share = (code == col).reshape(self.h, SS, self.w, SS).mean(axis=(1, 3))
            if col >= 0 and ((col >> 16) & 255, (col >> 8) & 255, col & 255) in self.lines:
                share = share * heavy
            better = share > best
            best[better] = share[better]
            out[better] = col
        im = np.zeros((self.h, self.w, 4), np.uint8)
        on = out >= 0
        im[on] = np.stack([(out >> 16) & 255, (out >> 8) & 255, out & 255, np.full_like(out, 255)], -1)[on]
        for x, y, rows, key in self.stamps:
            hh, ww = len(rows), max(map(len, rows))
            x0, y0 = round(x - ww / 2), round(y - hh / 2)
            for j, row in enumerate(rows):
                for i, ch in enumerate(row):
                    if ch in key and 0 <= x0 + i < self.w and 0 <= y0 + j < self.h:
                        im[y0 + j, x0 + i] = rgb(key[ch]) + (255,)
        #  a lone pixel sticking out of a straight edge is taken off
        p = np.pad(im[..., 3] > 0, 1)
        n4 = p[:-2, 1:-1].astype(int) + p[2:, 1:-1] + p[1:-1, :-2] + p[1:-1, 2:]
        wide = np.pad(n4 >= 3, 1)
        nub = (n4 == 1) & p[1:-1, 1:-1] & (wide[:-2, 1:-1] | wide[2:, 1:-1] | wide[1:-1, :-2] | wide[1:-1, 2:])
        im[nub] = 0
        #  the line round it all, one pixel of it: what is at its edge, darkened (a line there already is only made darker)
        solid = im[..., 3] > 0
        p = np.pad(solid, 1)
        edge = solid & ~(p[:-2, 1:-1] & p[2:, 1:-1] & p[1:-1, :-2] & p[1:-1, 2:])
        inks = np.zeros(solid.shape, bool)
        for col in self.lines:
            inks |= (im[..., :3] == col).all(-1)
        dark = np.array(rgb(outline))
        im[edge & inks, :3] = (im[edge & inks, :3] * 0.35 + dark * 0.65).astype(np.uint8)
        ring = (p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]) & ~solid
        bare = np.pad(edge & ~inks, 1)
        ring &= bare[:-2, 1:-1] | bare[2:, 1:-1] | bare[1:-1, :-2] | bare[1:-1, 2:]
        im[ring] = tuple(dark) + (255,)
        return Image.fromarray(im, "RGBA")
