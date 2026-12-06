//! The game's typeface (Space Grotesk, which comes inside the program): words set in a line, and each letter as triangles, kept once made.

use lyon::math::point;
use lyon::path::Path;
use lyon::tessellation::{BuffersBuilder, FillOptions, FillRule, FillTessellator, FillVertex, LineCap, LineJoin, StrokeOptions, StrokeTessellator, StrokeVertex, VertexBuffers};
use std::collections::HashMap;
use std::rc::Rc;

static FONT: &[u8] = include_bytes!("../assets/SpaceGrotesk.ttf");

pub struct Mesh {
    pub pts: Vec<[f32; 2]>,
    pub idx: Vec<u32>,
}

pub struct Glyph {
    pub id: u16,
    /// Where it starts, in ems from the start of the line.
    pub x: f32,
}

pub struct Run {
    pub glyphs: Vec<Glyph>,
    pub width: f32,
}

pub struct Font {
    faces: HashMap<u16, rustybuzz::Face<'static>>,
    runs: HashMap<(String, u16), Rc<Run>>,
    glyphs: HashMap<(u16, u16, bool), Rc<Mesh>>,
    outlines: HashMap<(u16, u16, u16, bool), Rc<Mesh>>,
    paths: HashMap<(u16, u16), Rc<Path>>,
}

struct Outliner {
    b: lyon::path::path::Builder,
    k: f32,
    open: bool,
}
impl rustybuzz::ttf_parser::OutlineBuilder for Outliner {
    fn move_to(&mut self, x: f32, y: f32) {
        if self.open {
            self.b.end(true);
        }
        self.b.begin(point(x * self.k, -y * self.k));
        self.open = true;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.b.line_to(point(x * self.k, -y * self.k));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.b.quadratic_bezier_to(point(x1 * self.k, -y1 * self.k), point(x * self.k, -y * self.k));
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.b.cubic_bezier_to(point(x1 * self.k, -y1 * self.k), point(x2 * self.k, -y2 * self.k), point(x * self.k, -y * self.k));
    }
    fn close(&mut self) {
        if self.open {
            self.b.end(true);
            self.open = false;
        }
    }
}

impl Font {
    pub fn new() -> Font {
        Font { faces: HashMap::new(), runs: HashMap::new(), glyphs: HashMap::new(), outlines: HashMap::new(), paths: HashMap::new() }
    }

    fn face(&mut self, weight: u16) -> &rustybuzz::Face<'static> {
        // (the typeface goes from 300 to 700: what is asked heavier is its heaviest)
        let w = weight.clamp(300, 700);
        self.faces.entry(w).or_insert_with(|| {
            let mut f = rustybuzz::Face::from_slice(FONT, 0).expect("the typeface that comes with the game");
            f.set_variations(&[rustybuzz::Variation { tag: rustybuzz::ttf_parser::Tag::from_bytes(b"wght"), value: w as f32 }]);
            f
        })
    }

    /// How far under the middle of a line its letters stand, in ems.
    pub fn middle(&mut self, weight: u16) -> f32 {
        let f = self.face(weight);
        let upem = f.units_per_em() as f32;
        (f.ascender() as f32 + f.descender() as f32) * 0.5 / upem
    }

    pub fn shape(&mut self, s: &str, weight: u16) -> Rc<Run> {
        let key = (s.to_owned(), weight);
        if let Some(r) = self.runs.get(&key) {
            return r.clone();
        }
        if self.runs.len() > 600 {
            self.runs.clear();
        }
        let f = self.face(weight);
        let upem = f.units_per_em() as f32;
        let mut b = rustybuzz::UnicodeBuffer::new();
        b.push_str(s);
        let out = rustybuzz::shape(f, &[], b);
        let mut x = 0.0;
        let mut glyphs = Vec::new();
        for (i, p) in out.glyph_infos().iter().zip(out.glyph_positions()) {
            glyphs.push(Glyph { id: i.glyph_id as u16, x: x + p.x_offset as f32 / upem });
            x += p.x_advance as f32 / upem;
        }
        let r = Rc::new(Run { glyphs, width: x });
        self.runs.insert(key, r.clone());
        r
    }

    fn path(&mut self, id: u16, weight: u16) -> Rc<Path> {
        if let Some(p) = self.paths.get(&(id, weight)) {
            return p.clone();
        }
        let f = self.face(weight);
        let mut o = Outliner { b: Path::builder(), k: 1.0 / f.units_per_em() as f32, open: false };
        f.outline_glyph(rustybuzz::ttf_parser::GlyphId(id), &mut o);
        if o.open {
            o.b.end(true);
        }
        let p = Rc::new(o.b.build());
        self.paths.insert((id, weight), p.clone());
        p
    }

    /// A letter, an em high. `px`: how many real pixels its em is drawn at (big letters are made finer).
    pub fn glyph(&mut self, id: u16, weight: u16, px: f32) -> Rc<Mesh> {
        let fine = px > 40.0;
        if let Some(m) = self.glyphs.get(&(id, weight, fine)) {
            return m.clone();
        }
        let p = self.path(id, weight);
        let mut g: VertexBuffers<[f32; 2], u32> = VertexBuffers::new();
        let tol = if fine { 0.0012 } else { 0.004 };
        let _ = FillTessellator::new().tessellate_path(&*p, &FillOptions::tolerance(tol).with_fill_rule(FillRule::NonZero), &mut BuffersBuilder::new(&mut g, |v: FillVertex| [v.position().x, v.position().y]));
        let m = Rc::new(Mesh { pts: g.vertices, idx: g.indices });
        self.glyphs.insert((id, weight, fine), m.clone());
        m
    }

    /// The line round a letter, `ratio` 64ths of an em wide.
    pub fn outline(&mut self, id: u16, weight: u16, ratio: u16, px: f32) -> Rc<Mesh> {
        let fine = px > 40.0;
        if let Some(m) = self.outlines.get(&(id, weight, ratio, fine)) {
            return m.clone();
        }
        if self.outlines.len() > 3000 {
            self.outlines.clear();
        }
        let p = self.path(id, weight);
        let mut g: VertexBuffers<[f32; 2], u32> = VertexBuffers::new();
        let tol = if fine { 0.0012 } else { 0.004 };
        let o = StrokeOptions::tolerance(tol).with_line_width(ratio as f32 / 64.0).with_line_cap(LineCap::Round).with_line_join(LineJoin::Round);
        let _ = StrokeTessellator::new().tessellate_path(&*p, &o, &mut BuffersBuilder::new(&mut g, |v: StrokeVertex| [v.position().x, v.position().y]));
        let m = Rc::new(Mesh { pts: g.vertices, idx: g.indices });
        self.outlines.insert((id, weight, ratio, fine), m.clone());
        m
    }
}
