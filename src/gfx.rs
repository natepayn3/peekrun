//! The card: what the canvas made goes to it here. Shapes are smoothed by four samples a pixel; what is clipped is clipped with the stencil.

use crate::canvas::{Canvas, Kind, Vertex};
use wgpu::util::DeviceExt;

static SPRITES: &[u8] = include_bytes!("../assets/peek.png");
static TITLES: [&[u8]; 2] = [include_bytes!("../assets/title_peek.png"), include_bytes!("../assets/title_akane.png")];

const MAIN: &str = "
struct U { size: vec2<f32>, time: f32, scale: f32, origin: vec2<f32>, pad: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;
struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) color: vec4<f32> };
@vertex fn vs(@location(0) pos: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) color: vec4<f32>) -> VO {
    var o: VO;
    o.pos = vec4<f32>((pos.x - u.origin.x) / u.size.x * 2.0 - 1.0, 1.0 - (pos.y - u.origin.y) / u.size.y * 2.0, 0.0, 1.0);
    o.uv = uv;
    o.color = color;
    return o;
}
@fragment fn fs_solid(i: VO) -> @location(0) vec4<f32> { return i.color; }
@fragment fn fs_image(i: VO) -> @location(0) vec4<f32> {
    let t = textureSample(tex, smp, i.uv);
    return vec4<f32>(t.rgb * t.a * i.color.rgb, t.a * i.color.a);
}
// The small picture, shown big: each of its pixels a square with sharp sides, whatever the size (only the seam between two is blended, a real pixel wide).
@fragment fn fs_layer(i: VO) -> @location(0) vec4<f32> {
    let ts = vec2<f32>(textureDimensions(tex));
    let p = i.uv * ts - 0.5;
    let ip = floor(p);
    let k = clamp((p - ip - 0.5) / max(fwidth(p), vec2<f32>(1e-5)) + 0.5, vec2<f32>(0.0), vec2<f32>(1.0));
    return textureSample(tex, smp, (ip + 0.5 + k) / ts) * i.color.a;
}
";

const STENCIL: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;

/// The ways of drawing, for one kind of target.
struct Pipes {
    solid: wgpu::RenderPipeline,
    image: wgpu::RenderPipeline,
    clip_push: wgpu::RenderPipeline,
    clip_pop: wgpu::RenderPipeline,
}
const SMALL: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct Gfx {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    /// How many samples a pixel the window is drawn with: four, or one where its pixels are too small to see the edges of (a phone's).
    samples: u32,
    big: Pipes,
    small: Pipes,
    blit: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    bind: wgpu::BindGroup,
    ubuf: wgpu::Buffer,
    /// The small picture's: what it is drawn with, and (once there is one) the picture, its stencil and what shows it.
    small_bind: wgpu::BindGroup,
    /// The title's two pictures, smoothed.
    art_bind: [wgpu::BindGroup; 2],
    small_ubuf: wgpu::Buffer,
    small_targets: Option<(u32, u32, wgpu::TextureView, wgpu::TextureView, wgpu::BindGroup)>,
    linear: wgpu::Sampler,
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    caps: (u64, u64),
    targets: Option<(u32, u32, wgpu::TextureView, wgpu::TextureView)>,
}

fn buffer(device: &wgpu::Device, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
}

fn attach<'a>(color: &'a wgpu::TextureView, resolve: Option<&'a wgpu::TextureView>, keep: bool) -> wgpu::RenderPassColorAttachment<'a> {
    wgpu::RenderPassColorAttachment { view: color, depth_slice: None, resolve_target: resolve, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: if keep { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard } } }
}
fn stencil_of(view: &wgpu::TextureView) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    wgpu::RenderPassDepthStencilAttachment { view, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }), stencil_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0), store: wgpu::StoreOp::Discard }) }
}

impl Gfx {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, samples: u32) -> Gfx {
        // her pictures, and the title's
        let load = |png: &'static [u8]| {
            let mut dec = png::Decoder::new(std::io::Cursor::new(png));
            dec.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
            let mut reader = dec.read_info().expect("the pictures that come with the game");
            let mut pixels = vec![0u8; reader.output_buffer_size().expect("the pictures' size")];
            let info = reader.next_frame(&mut pixels).expect("the pictures that come with the game");
            let size = wgpu::Extent3d { width: info.width, height: info.height, depth_or_array_layers: 1 };
            let tex = device.create_texture_with_data(
                &queue,
                &wgpu::TextureDescriptor { label: None, size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[] },
                wgpu::util::TextureDataOrder::LayerMajor,
                &pixels[..(info.width * info.height * 4) as usize],
            );
            tex.create_view(&Default::default())
        };
        let (view, titles) = (load(SPRITES), TITLES.map(load));
        // (pixel art: each of its pixels stays a square)
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Nearest, min_filter: wgpu::FilterMode::Nearest, ..Default::default() });
        let linear = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });

        let ubuf = buffer(&device, 32, wgpu::BufferUsages::UNIFORM);
        let small_ubuf = buffer(&device, 32, wgpu::BufferUsages::UNIFORM);
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry { binding: 0, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }, count: None },
                wgpu::BindGroupLayoutEntry { binding: 2, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
            ],
        });
        let group = |ubuf: &wgpu::Buffer, view: &wgpu::TextureView, sampler: &wgpu::Sampler| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(view) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(sampler) },
                ],
            })
        };
        let (bind, small_bind, art_bind) = (group(&ubuf, &view, &sampler), group(&small_ubuf, &view, &sampler), titles.map(|t| group(&ubuf, &t, &linear)));
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
        let main = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("shapes"), source: wgpu::ShaderSource::Wgsl(MAIN.into()) });

        let vlayout = wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<Vertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4] };
        // what is drawn shows where the stencil says as many clips as it is inside; a clip adds one there, and takes it away when it ends
        let face = |pass: wgpu::StencilOperation| wgpu::StencilFaceState { compare: wgpu::CompareFunction::Equal, fail_op: wgpu::StencilOperation::Keep, depth_fail_op: wgpu::StencilOperation::Keep, pass_op: pass };
        let make = |module: &wgpu::ShaderModule, vs: &str, fs: &str, vl: &wgpu::VertexBufferLayout, pass: wgpu::StencilOperation, paints: bool, samples: u32, format: wgpu::TextureFormat| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(fs),
                layout: Some(&pl),
                vertex: wgpu::VertexState { module, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[Some(vl.clone())] },
                primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: STENCIL,
                    depth_write_enabled: Some(false),
                    depth_compare: Some(wgpu::CompareFunction::Always),
                    stencil: wgpu::StencilState { front: face(pass), back: face(pass), read_mask: 0xff, write_mask: 0xff },
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState { count: samples, mask: !0, alpha_to_coverage_enabled: false },
                fragment: Some(wgpu::FragmentState {
                    module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: if paints { wgpu::ColorWrites::ALL } else { wgpu::ColorWrites::empty() } })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let keep = wgpu::StencilOperation::Keep;
        let pipes = |samples: u32, format: wgpu::TextureFormat| Pipes {
            solid: make(&main, "vs", "fs_solid", &vlayout, keep, true, samples, format),
            image: make(&main, "vs", "fs_image", &vlayout, keep, true, samples, format),
            clip_push: make(&main, "vs", "fs_solid", &vlayout, wgpu::StencilOperation::IncrementClamp, false, samples, format),
            clip_pop: make(&main, "vs", "fs_solid", &vlayout, wgpu::StencilOperation::DecrementClamp, false, samples, format),
        };
        let (big, small) = (pipes(samples, format), pipes(1, SMALL));
        let blit = make(&main, "vs", "fs_layer", &vlayout, keep, true, samples, format);
        let caps = (1 << 20, 1 << 19);
        let vbuf = buffer(&device, caps.0, wgpu::BufferUsages::VERTEX);
        let ibuf = buffer(&device, caps.1, wgpu::BufferUsages::INDEX);
        Gfx { device, queue, format, samples, big, small, blit, layout, bind, ubuf, small_bind, art_bind, small_ubuf, small_targets: None, linear, vbuf, ibuf, caps, targets: None }
    }

    /// Draws what the canvas holds onto `target`, `w` by `h` real pixels.
    pub fn render(&mut self, cv: &Canvas, target: &wgpu::TextureView, w: u32, h: u32, time: f32, scale: f32) {
        let (w, h) = (w.max(1), h.max(1));
        if !self.targets.as_ref().is_some_and(|t| t.0 == w && t.1 == h) {
            let tex = |format, label| {
                self.device
                    .create_texture(&wgpu::TextureDescriptor { label: Some(label), size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: self.samples, dimension: wgpu::TextureDimension::D2, format, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[] })
                    .create_view(&Default::default())
            };
            self.targets = Some((w, h, tex(self.format, "samples"), tex(STENCIL, "stencil")));
        }
        self.queue.write_buffer(&self.ubuf, 0, bytemuck::cast_slice(&[w as f32, h as f32, time, scale, 0.0, 0.0, 0.0, 0.0]));
        // the small picture, if this frame has one: what it is drawn into, as big as it says
        if let Some((r, [lw, lh])) = cv.layer {
            if !self.small_targets.as_ref().is_some_and(|t| t.0 == lw && t.1 == lh) {
                let tex = |format, usage| {
                    self.device
                        .create_texture(&wgpu::TextureDescriptor { label: Some("small"), size: wgpu::Extent3d { width: lw, height: lh, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage, view_formats: &[] })
                        .create_view(&Default::default())
                };
                let color = tex(SMALL, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING);
                let show = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: &self.layout,
                    entries: &[
                        wgpu::BindGroupEntry { binding: 0, resource: self.ubuf.as_entire_binding() },
                        wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&color) },
                        wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.linear) },
                    ],
                });
                self.small_targets = Some((lw, lh, color, tex(STENCIL, wgpu::TextureUsages::RENDER_ATTACHMENT), show));
            }
            self.queue.write_buffer(&self.small_ubuf, 0, bytemuck::cast_slice(&[r[2], r[3], time, scale * lw as f32 / r[2].max(1.0), r[0], r[1], 0.0, 0.0]));
        }
        let grow = |device: &wgpu::Device, buf: &mut wgpu::Buffer, cap: &mut u64, need: u64, usage| {
            if need > *cap {
                *cap = need.next_power_of_two();
                *buf = buffer(device, *cap, usage);
            }
        };
        let (vb, ib): (&[u8], &[u8]) = (bytemuck::cast_slice(&cv.verts), bytemuck::cast_slice(&cv.idx));
        grow(&self.device, &mut self.vbuf, &mut self.caps.0, vb.len() as u64, wgpu::BufferUsages::VERTEX);
        grow(&self.device, &mut self.ibuf, &mut self.caps.1, ib.len() as u64, wgpu::BufferUsages::INDEX);
        self.queue.write_buffer(&self.vbuf, 0, vb);
        self.queue.write_buffer(&self.ibuf, 0, ib);

        // what is between the marks is the small picture's; the rest is the window's
        let begin = cv.cmds.iter().position(|c| c.kind == Kind::LayerBegin);
        let end = cv.cmds.iter().position(|c| c.kind == Kind::LayerEnd).unwrap_or(cv.cmds.len());
        let (before, inside, after) = match begin {
            Some(b) if cv.layer.is_some() && b < end => (&cv.cmds[..b], &cv.cmds[b + 1..end], &cv.cmds[(end + 1).min(cv.cmds.len())..]),
            _ => (&cv.cmds[..], &cv.cmds[..0], &cv.cmds[..0]),
        };
        let mut enc = self.device.create_command_encoder(&Default::default());
        if let (false, Some((_, _, color, stencil, _))) = (inside.is_empty(), self.small_targets.as_ref()) {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("small"), color_attachments: &[Some(attach(color, None, true))], depth_stencil_attachment: Some(stencil_of(stencil)), timestamp_writes: None, occlusion_query_set: None, multiview_mask: None });
            self.draw(&mut pass, inside, &self.small, &self.small_bind);
        }
        {
            let (_, _, color, stencil) = self.targets.as_ref().unwrap();
            // (one sample a pixel: straight onto the window, with nothing to bring down to it after)
            let onto = if self.samples == 1 { attach(target, None, true) } else { attach(color, Some(target), false) };
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor { label: None, color_attachments: &[Some(onto)], depth_stencil_attachment: Some(stencil_of(stencil)), timestamp_writes: None, occlusion_query_set: None, multiview_mask: None });
            self.draw(&mut pass, before, &self.big, &self.bind);
            self.draw(&mut pass, after, &self.big, &self.bind);
        }
        self.queue.submit([enc.finish()]);
    }

    fn draw(&self, pass: &mut wgpu::RenderPass, cmds: &[crate::canvas::Cmd], pipes: &Pipes, bind: &wgpu::BindGroup) {
        pass.set_bind_group(0, bind, &[]);
        pass.set_index_buffer(self.ibuf.slice(..), wgpu::IndexFormat::Uint32);
        let mut last: Option<Kind> = None;
        for c in cmds {
            if last != Some(c.kind) {
                match c.kind {
                    Kind::Solid => pass.set_pipeline(&pipes.solid),
                    Kind::Image => pass.set_pipeline(&pipes.image),
                    Kind::Art(who) => {
                        pass.set_pipeline(&pipes.image);
                        pass.set_bind_group(0, &self.art_bind[who as usize], &[]);
                    }
                    Kind::ClipPush => pass.set_pipeline(&pipes.clip_push),
                    Kind::ClipPop => pass.set_pipeline(&pipes.clip_pop),
                    Kind::Layer => {
                        let Some(t) = self.small_targets.as_ref() else { continue };
                        pass.set_pipeline(&self.blit);
                        pass.set_bind_group(0, &t.4, &[]);
                    }
                    Kind::LayerBegin | Kind::LayerEnd => continue,
                }
                if matches!(last, Some(Kind::Layer | Kind::Art(_))) && !matches!(c.kind, Kind::Layer | Kind::Art(_)) {
                    pass.set_bind_group(0, bind, &[]);
                }
                pass.set_vertex_buffer(0, self.vbuf.slice(..));
                last = Some(c.kind);
            }
            pass.set_stencil_reference(if c.kind == Kind::ClipPop { c.depth + 1 } else { c.depth });
            pass.draw_indexed(c.start..c.start + c.count, 0, 0..1);
        }
    }

    /// One frame as a picture file (a test's): drawn off the screen, `w` by `h`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn shot(&mut self, cv: &Canvas, w: u32, h: u32, time: f32, scale: f32, path: &str) -> Result<(), String> {
        let tex = self.device.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: self.format, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[] });
        self.render(cv, &tex.create_view(&Default::default()), w, h, time, scale);
        let row = (w * 4).next_multiple_of(256);
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut enc = self.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) } },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.queue.submit([enc.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        buf.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        rx.recv().map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
        let data = buf.slice(..).get_mapped_range().map_err(|e| e.to_string())?;
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let line = &data[(y * row) as usize..(y * row + w * 4) as usize];
            for p in line.chunks(4) {
                // (straight colour, as a picture file has it)
                let a = p[3] as f32 / 255.0;
                let un = |v: u8| if a > 0.0 { (v as f32 / a).min(255.0) as u8 } else { 0 };
                out.extend_from_slice(&[un(p[0]), un(p[1]), un(p[2]), p[3]]);
            }
        }
        let file = std::fs::File::create(path).map_err(|e| format!("{path}: {e}"))?;
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().and_then(|mut wr| wr.write_image_data(&out)).map_err(|e| e.to_string())
    }
}
