//! What everything is drawn with: shapes turned into triangles, in the order they are asked for. Colours are straight here and
//! premultiplied on the way out; coordinates are logical pixels, y down.

use crate::text::Font;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Col {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

pub const WHITE: Col = Col { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
pub const BLACK: Col = Col { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };

pub const fn hex(v: u32) -> Col {
    Col { r: ((v >> 16) & 255) as f32 / 255.0, g: ((v >> 8) & 255) as f32 / 255.0, b: (v & 255) as f32 / 255.0, a: 1.0 }
}
pub fn rgb(r: f32, g: f32, b: f32) -> Col {
    Col { r: r.clamp(0.0, 1.0), g: g.clamp(0.0, 1.0), b: b.clamp(0.0, 1.0), a: 1.0 }
}
pub fn mix(a: Col, b: Col, t: f32) -> Col {
    Col { r: a.r + (b.r - a.r) * t, g: a.g + (b.g - a.g) * t, b: a.b + (b.b - a.b) * t, a: a.a + (b.a - a.a) * t }
}
impl Col {
    /// The same colour, that much of it.
    pub fn o(self, k: f32) -> Col {
        Col { a: self.a * k.clamp(0.0, 1.0), ..self }
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Solid,
    Image,
    /// One of the title's two pictures (0 Peek's, 1 Akane's): not pixel graphics but paintings, so shown smooth (see `Canvas::art`).
    Art(u8),
    ClipPush,
    ClipPop,
    /// What follows, up to `LayerEnd`, is drawn small (see `Canvas::layer_begin`); `Layer` is where that small picture is shown.
    LayerBegin,
    LayerEnd,
    Layer,
}

#[derive(Clone, Copy, Debug)]
pub struct Cmd {
    pub kind: Kind,
    pub start: u32,
    pub count: u32,
    /// How many clips it is inside: what the stencil has to say for it to show.
    pub depth: u32,
}

#[derive(Clone, Copy)]
pub struct Xf {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: f32,
    f: f32,
}
impl Xf {
    const ID: Xf = Xf { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };
    fn then(self, o: Xf) -> Xf {
        // o first, then self
        Xf { a: self.a * o.a + self.c * o.b, b: self.b * o.a + self.d * o.b, c: self.a * o.c + self.c * o.d, d: self.b * o.c + self.d * o.d, e: self.a * o.e + self.c * o.f + self.e, f: self.b * o.e + self.d * o.f + self.f }
    }
    fn ap(&self, p: [f32; 2]) -> [f32; 2] {
        [self.a * p[0] + self.c * p[1] + self.e, self.b * p[0] + self.d * p[1] + self.f]
    }
    fn mag(&self) -> f32 {
        ((self.a * self.d - self.b * self.c).abs()).sqrt().max(1e-4)
    }
}

pub enum Paint<'a> {
    Solid(Col),
    /// From one point to another, through colours at their places along the way (0 to 1).
    Linear([f32; 2], [f32; 2], &'a [(f32, Col)]),
}
impl From<Col> for Paint<'_> {
    fn from(c: Col) -> Self {
        Paint::Solid(c)
    }
}

pub struct TextOpts<'a> {
    pub size: f32,
    pub weight: u16,
    /// 0 its left edge is at x, 0.5 its middle, 1 its right edge.
    pub ax: f32,
    pub paint: Paint<'a>,
    pub outline: Option<(f32, Col)>,
    /// How far down each letter is moved (its number in the text).
    pub letter_dy: Option<&'a dyn Fn(usize) -> f32>,
}

pub struct Canvas {
    pub verts: Vec<Vertex>,
    pub idx: Vec<u32>,
    pub cmds: Vec<Cmd>,
    pub font: Font,
    xf: Vec<Xf>,
    alpha: Vec<f32>,
    clips: Vec<(u32, u32)>,
    pts: Vec<[f32; 2]>,
    tri: Vec<u32>,
    /// The small picture of this frame, if there is one: the box it fills (real pixels: left, top, width, height) and how many pixels it has.
    pub layer: Option<([f32; 4], [u32; 2])>,
    grid: f32,
}

impl Canvas {
    pub fn new() -> Canvas {
        Canvas {
            verts: Vec::new(), idx: Vec::new(), cmds: Vec::new(), font: Font::new(),
            xf: vec![Xf::ID], alpha: vec![1.0], clips: Vec::new(), pts: Vec::new(), tri: Vec::new(),
            layer: None, grid: 1.0,
        }
    }

    /// A new frame, `scale` real pixels to a logical one.
    pub fn begin(&mut self, scale: f32) {
        self.verts.clear();
        self.idx.clear();
        self.cmds.clear();
        self.clips.clear();
        self.xf.clear();
        self.xf.push(Xf { a: scale, b: 0.0, c: 0.0, d: scale, e: 0.0, f: 0.0 });
        self.alpha.clear();
        self.alpha.push(1.0);
        self.layer = None;
        self.grid = 1.0;
    }

    /// What is drawn from here to `layer_end` goes into a small picture, `lw` by `lh` pixels with no smoothing, which fills this box: pixel
    /// graphics. `layer_draw` then shows it. (Not inside a clip.)
    pub fn layer_begin(&mut self, x: f32, y: f32, w: f32, h: f32, lw: u32, lh: u32) {
        let xf = self.cur();
        let (o, m) = (xf.ap([x, y]), xf.mag());
        self.layer = Some(([o[0], o[1], w * m, h * m], [lw, lh]));
        self.grid = lw as f32 / (w * m);
        self.cmds.push(Cmd { kind: Kind::LayerBegin, start: 0, count: 0, depth: 0 });
    }
    pub fn layer_end(&mut self) {
        self.grid = 1.0;
        self.cmds.push(Cmd { kind: Kind::LayerEnd, start: 0, count: 0, depth: 0 });
    }
    /// The small picture, in its box.
    pub fn layer_draw(&mut self) {
        let Some((r, _)) = self.layer else { return };
        let base = self.verts.len() as u32;
        let start = self.idx.len() as u32;
        let a = self.al();
        for (px, py, u, v) in [(r[0], r[1], 0.0, 0.0), (r[0] + r[2], r[1], 1.0, 0.0), (r[0] + r[2], r[1] + r[3], 1.0, 1.0), (r[0], r[1] + r[3], 0.0, 1.0)] {
            self.verts.push(Vertex { pos: [px, py], uv: [u, v], color: [a, a, a, a] });
        }
        self.idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        self.cmd(Kind::Layer, start, 6);
    }

    fn cur(&self) -> Xf {
        *self.xf.last().unwrap()
    }
    fn al(&self) -> f32 {
        *self.alpha.last().unwrap()
    }
    /// How many real pixels a logical one is, here (the small picture's own pixels, inside one).
    fn px(&self) -> f32 {
        self.cur().mag() * self.grid
    }

    // ── groups ──
    pub fn push_move(&mut self, dx: f32, dy: f32) {
        let x = self.cur().then(Xf { e: dx, f: dy, ..Xf::ID });
        self.xf.push(x);
    }
    /// What is drawn until the next `pop` is turned `deg` degrees (clockwise on the screen) about (cx, cy).
    pub fn push_turn(&mut self, cx: f32, cy: f32, deg: f32) {
        let (s, co) = deg.to_radians().sin_cos();
        let turn = Xf { a: co, b: s, c: -s, d: co, e: cx - co * cx + s * cy, f: cy - s * cx - co * cy };
        let x = self.cur().then(turn);
        self.xf.push(x);
    }
    pub fn pop(&mut self) {
        if self.xf.len() > 1 {
            self.xf.pop();
        }
    }
    pub fn push_alpha(&mut self, a: f32) {
        let v = self.al() * a.clamp(0.0, 1.0);
        self.alpha.push(v);
    }
    pub fn pop_alpha(&mut self) {
        if self.alpha.len() > 1 {
            self.alpha.pop();
        }
    }

    fn cmd(&mut self, kind: Kind, start: u32, count: u32) {
        if count == 0 {
            return;
        }
        let depth = self.clips.len() as u32;
        if let Some(l) = self.cmds.last_mut() {
            if l.kind == kind && l.depth == depth && (kind == Kind::Solid || kind == Kind::Image) && l.start + l.count == start {
                l.count += count;
                return;
            }
        }
        self.cmds.push(Cmd { kind, start, count, depth });
    }

    /// What is in `pts` and `tri` goes out, painted.
    fn emit(&mut self, paint: &Paint, kind: Kind) {
        let x = self.cur();
        let al = self.al();
        let start = self.idx.len() as u32;
        match paint {
            Paint::Solid(c) => {
                let a = c.a * al;
                if a <= 0.003 && kind == Kind::Solid {
                    self.pts.clear();
                    self.tri.clear();
                    return;
                }
                let col = [c.r * a, c.g * a, c.b * a, a];
                let base = self.verts.len() as u32;
                for p in &self.pts {
                    self.verts.push(Vertex { pos: x.ap(*p), uv: [0.0, 0.0], color: col });
                }
                for i in &self.tri {
                    self.idx.push(base + i);
                }
            }
            Paint::Linear(p0, p1, stops) => {
                let d = [p1[0] - p0[0], p1[1] - p0[1]];
                let dd = (d[0] * d[0] + d[1] * d[1]).max(1e-6);
                let tv = |p: [f32; 2]| ((p[0] - p0[0]) * d[0] + (p[1] - p0[1]) * d[1]) / dd;
                let at = |t: f32| -> Col {
                    if t <= stops[0].0 {
                        return stops[0].1;
                    }
                    for w in stops.windows(2) {
                        if t <= w[1].0 {
                            return mix(w[0].1, w[1].1, (t - w[0].0) / (w[1].0 - w[0].0).max(1e-6));
                        }
                    }
                    stops[stops.len() - 1].1
                };
                // each triangle is cut where the colours change, so every piece is one even blend
                let mut poly: Vec<([f32; 2], f32)> = Vec::with_capacity(8);
                let mut tmp: Vec<([f32; 2], f32)> = Vec::with_capacity(8);
                for t3 in self.tri.chunks(3) {
                    let v: [([f32; 2], f32); 3] = [(self.pts[t3[0] as usize], tv(self.pts[t3[0] as usize])), (self.pts[t3[1] as usize], tv(self.pts[t3[1] as usize])), (self.pts[t3[2] as usize], tv(self.pts[t3[2] as usize]))];
                    for k in 0..=stops.len() {
                        let lo = if k == 0 { f32::NEG_INFINITY } else { stops[k - 1].0 };
                        let hi = if k == stops.len() { f32::INFINITY } else { stops[k].0 };
                        if v.iter().all(|p| p.1 <= lo) || v.iter().all(|p| p.1 >= hi) {
                            continue;
                        }
                        poly.clear();
                        poly.extend_from_slice(&v);
                        for (edge, keep_above) in [(lo, true), (hi, false)] {
                            if !edge.is_finite() {
                                continue;
                            }
                            tmp.clear();
                            for i in 0..poly.len() {
                                let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                                let (ina, inb) = if keep_above { (a.1 >= edge, b.1 >= edge) } else { (a.1 <= edge, b.1 <= edge) };
                                if ina {
                                    tmp.push(a);
                                }
                                if ina != inb {
                                    let s = (edge - a.1) / (b.1 - a.1);
                                    tmp.push(([a.0[0] + (b.0[0] - a.0[0]) * s, a.0[1] + (b.0[1] - a.0[1]) * s], edge));
                                }
                            }
                            std::mem::swap(&mut poly, &mut tmp);
                        }
                        if poly.len() < 3 {
                            continue;
                        }
                        let base = self.verts.len() as u32;
                        for (p, t) in &poly {
                            let c = at(*t);
                            let a = c.a * al;
                            self.verts.push(Vertex { pos: x.ap(*p), uv: [0.0, 0.0], color: [c.r * a, c.g * a, c.b * a, a] });
                        }
                        for i in 1..poly.len() as u32 - 1 {
                            self.idx.extend_from_slice(&[base, base + i, base + i + 1]);
                        }
                    }
                }
            }
        }
        self.pts.clear();
        self.tri.clear();
        let count = self.idx.len() as u32 - start;
        self.cmd(kind, start, count);
    }


    fn fan(&mut self) {
        let n = self.pts.len() as u32;
        for i in 1..n.saturating_sub(1) {
            self.tri.extend_from_slice(&[0, i, i + 1]);
        }
    }

    fn segs(&self, r: f32) -> usize {
        ((r * self.px()).max(0.5).sqrt() * 5.0).ceil().clamp(8.0, 120.0) as usize
    }

    fn geo_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32) {
        let n = self.segs(rx.max(ry));
        for i in 0..n {
            let (s, c) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
            self.pts.push([cx + rx * c, cy + ry * s]);
        }
        self.fan();
    }

    /// The edge of a box with round corners, as points going round it; the same number whatever its size.
    fn round_points(&self, x: f32, y: f32, w: f32, h: f32, r: f32, n: usize, out: &mut Vec<[f32; 2]>) {
        let r = r.max(0.0).min(w.min(h) * 0.5);
        let corners = [(x + w - r, y + r, -90.0f32), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 90.0), (x + r, y + r, 180.0)];
        for (cx, cy, a0) in corners {
            for i in 0..=n {
                let (s, c) = (a0 + 90.0 * i as f32 / n as f32).to_radians().sin_cos();
                out.push([cx + r * c, cy + r * s]);
            }
        }
    }

    fn geo_rbox(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        if r <= 0.01 {
            self.pts.extend_from_slice(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h]]);
        } else {
            let n = (self.segs(r) / 4).max(2);
            let mut out = std::mem::take(&mut self.pts);
            self.round_points(x, y, w, h, r, n, &mut out);
            self.pts = out;
        }
        self.fan();
    }

    fn strip(&mut self, n: usize) {
        // pts: n outer points then n inner ones
        let n = n as u32;
        for i in 0..n {
            let j = (i + 1) % n;
            self.tri.extend_from_slice(&[i, j, n + i, j, n + j, n + i]);
        }
    }

    // ── shapes ──
    pub fn ellipse<'a>(&mut self, cx: f32, cy: f32, r: f32, p: impl Into<Paint<'a>>) {
        self.oval(cx, cy, r, r, p);
    }
    /// An ellipse with a radius each way.
    pub fn oval<'a>(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, p: impl Into<Paint<'a>>) {
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        self.geo_ellipse(cx, cy, rx, ry);
        self.emit(&p.into(), Kind::Solid);
    }
    /// The outline of an ellipse.
    pub fn ring(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, w: f32, c: Col) {
        let (w, c) = self.thin(w, c);
        if w <= 0.0 || rx <= 0.0 || ry <= 0.0 {
            return;
        }
        let n = self.segs(rx.max(ry) + w);
        for k in [0.5, -0.5] {
            for i in 0..n {
                let (s, co) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
                self.pts.push([cx + (rx + k * w).max(0.0) * co, cy + (ry + k * w).max(0.0) * s]);
            }
        }
        self.strip(n);
        self.emit(&Paint::Solid(c), Kind::Solid);
    }
    /// A box from its top left corner.
    pub fn rect<'a>(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, p: impl Into<Paint<'a>>) {
        self.geo_rbox(x, y, w, h, r);
        self.emit(&p.into(), Kind::Solid);
    }
    /// A box about its middle.
    pub fn rectc<'a>(&mut self, cx: f32, cy: f32, w: f32, h: f32, r: f32, p: impl Into<Paint<'a>>) {
        self.rect(cx - w * 0.5, cy - h * 0.5, w, h, r, p);
    }
    pub fn rect_stroke(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, sw: f32, c: Col) {
        let (sw, c) = self.thin(sw, c);
        if sw <= 0.0 || w <= 0.0 || h <= 0.0 {
            return;
        }
        let n = (self.segs(r.max(1.0)) / 4).max(2);
        let hw = sw * 0.5;
        let r = r.max(0.0).min(w.min(h) * 0.5);
        let mut out = std::mem::take(&mut self.pts);
        self.round_points(x - hw, y - hw, w + sw, h + sw, r + hw, n, &mut out);
        self.round_points(x + hw, y + hw, (w - sw).max(0.0), (h - sw).max(0.0), (r - hw).max(0.0), n, &mut out);
        self.pts = out;
        self.strip((n + 1) * 4);
        self.emit(&Paint::Solid(c), Kind::Solid);
    }
    /// Something thinner than a real pixel is drawn a pixel wide and that much fainter.
    fn thin(&self, w: f32, c: Col) -> (f32, Col) {
        let px = self.px();
        if w > 0.0 && w * px < 1.0 {
            (1.0 / px, c.o(w * px))
        } else {
            (w, c)
        }
    }

    /// A line with round ends.
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, c: Col) {
        let (w, c) = self.thin(w, c);
        if w <= 0.0 {
            return;
        }
        let r = w * 0.5;
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len = dx.hypot(dy);
        let (ux, uy) = if len > 1e-5 { (dx / len, dy / len) } else { (1.0, 0.0) };
        let n = (self.segs(r) / 2).clamp(3, 24);
        let a0 = uy.atan2(ux);
        for i in 0..=n {
            let a = a0 - std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / n as f32;
            self.pts.push([x1 + r * a.cos(), y1 + r * a.sin()]);
        }
        for i in 0..=n {
            let a = a0 + std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / n as f32;
            self.pts.push([x0 + r * a.cos(), y0 + r * a.sin()]);
        }
        self.fan();
        self.emit(&Paint::Solid(c), Kind::Solid);
    }

    // ── clipping: only what falls inside the shape shows, until `unclip` ──
    pub fn clip_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        self.geo_rbox(x, y, w.max(0.0), h.max(0.0), r);
        let start = self.idx.len() as u32;
        // (cmd() counts the clips there are: this one is drawn inside those before it)
        self.emit(&Paint::Solid(WHITE), Kind::ClipPush);
        let count = self.idx.len() as u32 - start;
        if count == 0 {
            // nothing to be inside of: a sliver far away
            self.pts.extend_from_slice(&[[-9e4, -9e4], [-9e4 + 0.1, -9e4], [-9e4, -9e4 + 0.1]]);
            self.tri.extend_from_slice(&[0, 1, 2]);
            self.emit(&Paint::Solid(WHITE), Kind::ClipPush);
        }
        let count = self.idx.len() as u32 - start;
        self.clips.push((start, count));
    }
    pub fn unclip(&mut self) {
        if let Some((start, count)) = self.clips.pop() {
            let depth = self.clips.len() as u32;
            self.cmds.push(Cmd { kind: Kind::ClipPop, start, count, depth });
        }
    }

    /// A piece of the picture (`uv`: left, top, right, bottom, 0 to 1) in a box.
    pub fn image(&mut self, x: f32, y: f32, w: f32, h: f32, uv: [f32; 4], alpha: f32) {
        self.image_tint(x, y, w, h, uv, alpha, [1.0; 3]);
    }

    /// The same, its colours multiplied by `tint` (the night on what is far off).
    pub fn image_tint(&mut self, x: f32, y: f32, w: f32, h: f32, uv: [f32; 4], alpha: f32, tint: [f32; 3]) {
        let a = alpha.clamp(0.0, 1.0) * self.al();
        if a <= 0.003 {
            return;
        }
        let xf = self.cur();
        let base = self.verts.len() as u32;
        let start = self.idx.len() as u32;
        let col = [tint[0] * a, tint[1] * a, tint[2] * a, a];
        for (px, py, u, v) in [(x, y, uv[0], uv[1]), (x + w, y, uv[2], uv[1]), (x + w, y + h, uv[2], uv[3]), (x, y + h, uv[0], uv[3])] {
            self.verts.push(Vertex { pos: xf.ap([px, py]), uv: [u, v], color: col });
        }
        self.idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        self.cmd(Kind::Image, start, 6);
    }

    /// The title's picture of `who`, the whole of it, in this box. (Not into the small picture: it is not pixel graphics.)
    pub fn art(&mut self, who: u8, x: f32, y: f32, w: f32, h: f32, alpha: f32) {
        let a = alpha.clamp(0.0, 1.0) * self.al();
        if a <= 0.003 {
            return;
        }
        let xf = self.cur();
        let (base, start) = (self.verts.len() as u32, self.idx.len() as u32);
        for (px, py, u, v) in [(x, y, 0.0, 0.0), (x + w, y, 1.0, 0.0), (x + w, y + h, 1.0, 1.0), (x, y + h, 0.0, 1.0)] {
            self.verts.push(Vertex { pos: xf.ap([px, py]), uv: [u, v], color: [a; 4] });
        }
        self.idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        self.cmd(Kind::Art(who), start, 6);
    }

    // ── words ──
    /// In the small picture: how many of its pixels a letter's dot is for words this size, and how big one of its pixels is.
    fn pixel_scale(&self, size: f32) -> (usize, f32) {
        let dot = 1.0 / self.px();
        (((size / dot) / 9.0).round().max(1.0) as usize, dot)
    }
    /// How wide words are, in the small picture's pixels, `k` of them to a dot. Heavy ones are struck twice, a pixel apart: only where a dot
    /// is two pixels or more, or the letters would close up.
    fn pixel_wide(s: &str, weight: u16, k: usize) -> usize {
        let bold = (weight >= 700 && k >= 2) as usize;
        s.chars().map(|c| (crate::pixfont::width(c) + 1) * k + bold).sum::<usize>().saturating_sub(k)
    }
    /// Words in the small picture: marked on a grid of its pixels, then what is round them (the marks grown), then the letters, in runs along each row.
    fn pixel_text(&mut self, s: &str, x: f32, y: f32, o: TextOpts) -> f32 {
        let (k, dot) = self.pixel_scale(o.size);
        let bold = (o.weight >= 700 && k >= 2) as usize;
        let wide = Self::pixel_wide(s, o.weight, k);
        let grow = o.outline.filter(|(w, c)| *w > 0.0 && c.a > 0.003).map_or(0, |(w, _)| ((w / dot).round().max(1.0) as usize).min(k)); // (no thicker than a dot of the letters: they stay open)
        let dys: Vec<i32> = s.chars().enumerate().map(|(n, _)| o.letter_dy.map_or(0, |f| (f(n) / dot).round() as i32)).collect();
        let pad = grow + dys.iter().map(|d| d.unsigned_abs() as usize).max().unwrap_or(0) + 1;
        let (gw, gh) = (wide + 2 * pad, 9 * k + 2 * pad);
        let mut on = vec![false; gw * gh];
        let mut cx = pad;
        for (n, ch) in s.chars().enumerate() {
            for (r, row) in crate::pixfont::glyph(ch).split('/').enumerate() {
                for (i, b) in row.bytes().enumerate() {
                    if b != b'#' {
                        continue;
                    }
                    let (px0, py0) = (cx + i * k, (pad as i32 + dys[n]) as usize + r * k);
                    for yy in py0..py0 + k {
                        on[yy * gw + px0..yy * gw + px0 + k + bold].fill(true);
                    }
                }
            }
            cx += (crate::pixfont::width(ch) + 1) * k + bold;
        }
        let left = ((x - wide as f32 * dot * o.ax) / dot).round() * dot - pad as f32 * dot;
        let top = ((y - 3.5 * k as f32 * dot) / dot).round() * dot - pad as f32 * dot;
        let runs = |cv: &mut Canvas, cells: &[bool], paint: &Paint| {
            for r in 0..gh {
                let row = &cells[r * gw..(r + 1) * gw];
                let mut i = 0;
                while i < gw {
                    if !row[i] {
                        i += 1;
                        continue;
                    }
                    let j = (i..gw).find(|&j| !row[j]).unwrap_or(gw);
                    cv.geo_rbox(left + i as f32 * dot, top + r as f32 * dot, (j - i) as f32 * dot, dot, 0.0);
                    cv.emit(paint, Kind::Solid);
                    i = j;
                }
            }
        };
        if let (true, Some((_, oc))) = (grow > 0, o.outline) {
            // grown: along the rows, then down the columns
            let mut a = vec![false; gw * gh];
            for r in 0..gh {
                for i in 0..gw {
                    a[r * gw + i] = (i.saturating_sub(grow)..(i + grow + 1).min(gw)).any(|j| on[r * gw + j]);
                }
            }
            let mut b = vec![false; gw * gh];
            for r in 0..gh {
                for i in 0..gw {
                    b[r * gw + i] = (r.saturating_sub(grow)..(r + grow + 1).min(gh)).any(|q| a[q * gw + i]);
                }
            }
            runs(self, &b, &Paint::Solid(oc));
        }
        runs(self, &on, &o.paint);
        wide as f32 * dot
    }

    pub fn text_width(&mut self, s: &str, size: f32, weight: u16) -> f32 {
        if self.grid != 1.0 {
            let (k, dot) = self.pixel_scale(size);
            return Self::pixel_wide(s, weight, k) as f32 * dot;
        }
        self.font.shape(s, weight).width * size
    }

    /// Words on one line, their middle (up and down) at y. How wide they came out.
    pub fn text(&mut self, s: &str, x: f32, y: f32, o: TextOpts) -> f32 {
        if s.is_empty() {
            return 0.0;
        }
        // in the small picture: its own letters, dot by dot
        if self.grid != 1.0 {
            return self.pixel_text(s, x, y, o);
        }
        let run = self.font.shape(s, o.weight);
        let width = run.width * o.size;
        let x0 = x - width * o.ax;
        let base = y + self.font.middle(o.weight) * o.size;
        let tol_px = self.px() * o.size;
        // what is round the letters first, then the letters
        if let Some((ow, oc)) = o.outline {
            if ow > 0.0 && oc.a > 0.003 {
                let ratio = ((2.0 * ow / o.size) * 64.0).round().clamp(1.0, 64.0) as u16;
                for (n, g) in run.glyphs.iter().enumerate() {
                    let dy = o.letter_dy.map_or(0.0, |f| f(n));
                    let m = self.font.outline(g.id, o.weight, ratio, tol_px);
                    self.put_glyph(&m, x0 + g.x * o.size, base + dy, o.size, &Paint::Solid(oc));
                }
            }
        }
        for (n, g) in run.glyphs.iter().enumerate() {
            let dy = o.letter_dy.map_or(0.0, |f| f(n));
            let m = self.font.glyph(g.id, o.weight, tol_px);
            self.put_glyph(&m, x0 + g.x * o.size, base + dy, o.size, &o.paint);
        }
        width
    }

    fn put_glyph(&mut self, m: &crate::text::Mesh, x: f32, y: f32, size: f32, paint: &Paint) {
        if m.idx.is_empty() {
            return;
        }
        for p in &m.pts {
            self.pts.push([x + p[0] * size, y + p[1] * size]);
        }
        self.tri.extend_from_slice(&m.idx);
        self.emit(paint, Kind::Solid);
    }
}

/// The plain way to ask for words.
pub fn t<'a>(size: f32, weight: u16, ax: f32, c: Col) -> TextOpts<'a> {
    TextOpts { size, weight, ax, paint: Paint::Solid(c), outline: None, letter_dy: None }
}
