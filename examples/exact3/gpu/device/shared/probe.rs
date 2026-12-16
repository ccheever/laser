// The published K forms against the stock Rust crate. Seeded; the first
// difference is printed and the run fails. Counts come from the run.
//   handles: random create, destroy, use, replace, commit, cancel and
//     device resets, each answered by K's table and by Rust's validator
//     (validate on the frame so far); verdicts and reason texts match.
//   commands: random commands of every variant and Rust's own corpus,
//     pushed through K and finished; bytes match encode and encode_live;
//     each command fits a loan of exactly its size and is refused by one
//     byte less with the stream unchanged.
//   keys: K's byte order and equality of keys against Rust's derived
//     order, and a module table's rows against a BTreeMap's order.
#[path = "consumer.rs"]
mod k;
use exact_gpu_device::*;
use std::collections::BTreeMap;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545f4914f6cdd1d)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
    fn u32(&mut self) -> u32 {
        // Edge values often, as the wire examples do.
        match self.below(4) {
            0 => [0, 1, u32::MAX, 1 << 31][self.below(4) as usize],
            _ => self.next() as u32,
        }
    }
    fn u64(&mut self) -> u64 {
        match self.below(4) {
            0 => [0, 1, u64::MAX, 1 << 63][self.below(4) as usize],
            _ => self.next(),
        }
    }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[self.below(xs.len() as u64) as usize]
    }
}

macro_rules! all {
    ($t:ident: $($v:ident),*) => { &[$($t::$v),*] };
}
const KINDS: &[Kind] = all!(Kind: Buffer, Texture, TextureView, Sampler, ShaderModule, BindGroupLayout, BindGroup, PipelineLayout, RenderPipeline, ComputePipeline);
const FORMATS: &[Format] = all!(Format: Rgba8Unorm, Rgba8UnormSrgb, Bgra8Unorm, Bgra8UnormSrgb, Depth32Float, R8Unorm, Rgba16Float, Rg16Float, R32Uint, R32Float, Astc4x4Unorm, Astc4x4UnormSrgb, Astc8x8Unorm, Astc8x8UnormSrgb, Bc7RgbaUnorm, Bc7RgbaUnormSrgb);
const SAMPLES: &[SampleCount] = all!(SampleCount: One, Two, Four);
const STEPS: &[VertexStep] = all!(VertexStep: Vertex, Instance);
const VFORMATS: &[VertexFormat] = all!(VertexFormat: Float32, Float32x2, Float32x3, Float32x4, Uint32, Unorm8x4);
const TOPOLOGIES: &[Topology] = all!(Topology: PointList, LineList, LineStrip, TriangleList, TriangleStrip);
const CULLS: &[Cull] = all!(Cull: None, Front, Back);
const FRONTS: &[FrontFace] = all!(FrontFace: Ccw, Cw);
const INDEX: &[IndexFormat] = all!(IndexFormat: Uint16, Uint32);
const COMPARES: &[Compare] = all!(Compare: Never, Less, Equal, LessEqual, Greater, NotEqual, GreaterEqual, Always);
const STENCILS: &[StencilOp] = all!(StencilOp: Keep, Zero, Replace, Invert, IncrementClamp, DecrementClamp, IncrementWrap, DecrementWrap);
const FACTORS: &[BlendFactor] = all!(BlendFactor: Zero, One, Src, OneMinusSrc, SrcAlpha, OneMinusSrcAlpha, Dst, OneMinusDst, DstAlpha, OneMinusDstAlpha, Constant, OneMinusConstant);
const OPS: &[BlendOp] = all!(BlendOp: Add, Subtract, ReverseSubtract, Min, Max);
const ADDRESS: &[AddressMode] = all!(AddressMode: ClampToEdge, Repeat, MirrorRepeat);
const FILTERS: &[Filter] = all!(Filter: Nearest, Linear);
const STAGES: &[Stages] = all!(Stages: Vertex, Fragment, VertexFragment, Compute);
const BKINDS: &[BindingKind] = all!(BindingKind: Uniform, StorageRead, Texture, Sampler, DepthTexture, ComparisonSampler, TextureArray, StorageReadWrite, StorageTextureWriteRgba16Float, StorageTextureWriteR32Float, StorageTextureWriteRgba8Unorm, TextureUnfilterable, TextureUint);
const STORES: &[Store] = all!(Store: Store, Discard);

fn h<T>(r: &mut Rng) -> Handle<T> {
    Handle::new(r.u32(), r.u32())
}
fn span(r: &mut Rng) -> Span {
    Span { start: r.u32(), end: r.u32() }
}
fn range(r: &mut Rng) -> ByteRange {
    ByteRange { offset: r.u32(), length: r.u32() }
}
fn rect(r: &mut Rng) -> Rect {
    Rect { x: r.u32(), y: r.u32(), width: r.u32(), height: r.u32() }
}
fn s(r: &mut Rng) -> Scalar {
    Scalar(r.u32())
}
fn texture(r: &mut Rng) -> TextureDesc {
    TextureDesc {
        size: Size { width: r.u32(), height: r.u32() },
        format: r.pick(FORMATS),
        usage: TextureUsage(r.u32()),
        samples: r.pick(SAMPLES),
        layers: r.u32(),
    }
}
fn sampler(r: &mut Rng) -> SamplerDesc {
    SamplerDesc {
        address: r.pick(ADDRESS),
        mag: r.pick(FILTERS),
        min: r.pick(FILTERS),
        mipmap: r.pick(FILTERS),
        compare: if r.below(2) == 0 { None } else { Some(r.pick(COMPARES)) },
    }
}
fn blend(r: &mut Rng) -> BlendComponent {
    BlendComponent { src: r.pick(FACTORS), dst: r.pick(FACTORS), operation: r.pick(OPS) }
}
fn face(r: &mut Rng) -> StencilFace {
    StencilFace { compare: r.pick(COMPARES), fail: r.pick(STENCILS), depth_fail: r.pick(STENCILS), pass: r.pick(STENCILS) }
}
fn n(r: &mut Rng) -> usize {
    r.below(4) as usize
}

fn command(r: &mut Rng) -> Command {
    use Command::*;
    match r.below(41) {
        0 => CreateBuffer(h(r), BufferDesc { size: r.u64(), usage: BufferUsage(r.u32()) }),
        1 => CreateTexture(h(r), texture(r)),
        2 => CreateTextureView(h(r), h(r)),
        3 => CreateSampler(h(r), sampler(r)),
        4 => CreateShaderModule(h(r), range(r), Capabilities(r.u32())),
        5 => CreateBindGroupLayout(h(r), (0..n(r)).map(|_| BindingLayout { binding: r.u32(), visibility: r.pick(STAGES), kind: r.pick(BKINDS) }).collect()),
        6 => CreateBindGroup(
            h(r),
            h(r),
            (0..n(r))
                .map(|_| Binding {
                    binding: r.u32(),
                    resource: match r.below(3) {
                        0 => BindingResource::Buffer(h(r), r.u64(), r.u64()),
                        1 => BindingResource::Texture(h(r)),
                        _ => BindingResource::Sampler(h(r)),
                    },
                })
                .collect(),
        ),
        7 => CreatePipelineLayout(h(r), (0..n(r)).map(|_| h(r)).collect()),
        8 => CreateRenderPipeline(
            h(r),
            PipelineDesc {
                layout: h(r),
                shader: h(r),
                vertex_entry: range(r),
                fragment_entry: if r.below(2) == 0 { None } else { Some(range(r)) },
                vertices: (0..n(r))
                    .map(|_| VertexLayout {
                        stride: r.u64(),
                        step: r.pick(STEPS),
                        attributes: (0..n(r)).map(|_| VertexAttribute { format: r.pick(VFORMATS), offset: r.u64(), location: r.u32() }).collect(),
                    })
                    .collect(),
                targets: (0..n(r))
                    .map(|_| ColorTarget {
                        format: r.pick(FORMATS),
                        blend: if r.below(2) == 0 { None } else { Some(BlendState { color: blend(r), alpha: blend(r) }) },
                        write_mask: r.u32(),
                    })
                    .collect(),
                depth: if r.below(2) == 0 {
                    None
                } else {
                    Some(DepthState {
                        format: r.pick(FORMATS),
                        write: r.below(2) == 1,
                        compare: r.pick(COMPARES),
                        stencil: StencilState { front: face(r), back: face(r), read_mask: r.u32(), write_mask: r.u32() },
                        bias_constant: r.u32() as i32,
                        bias_slope: s(r),
                    })
                },
                topology: r.pick(TOPOLOGIES),
                strip_index: if r.below(2) == 0 { None } else { Some(r.pick(INDEX)) },
                samples: r.pick(SAMPLES),
                cull: r.pick(CULLS),
                front: r.pick(FRONTS),
            },
        ),
        9 => Destroy(r.pick(KINDS), h(r)),
        10 => WriteBuffer { buffer: h(r), offset: r.u64(), bytes: range(r) },
        11 => WriteTexture(h(r), rect(r), range(r), r.u32(), r.u32()),
        12 => BeginRenderPass(PassDesc {
            colors: (0..n(r))
                .map(|_| ColorAttachment {
                    view: h(r),
                    resolve: if r.below(2) == 0 { None } else { Some(h(r)) },
                    load: if r.below(2) == 0 { ColorLoad::Load } else { ColorLoad::Clear([s(r), s(r), s(r), s(r)]) },
                    store: r.pick(STORES),
                })
                .collect(),
            depth: if r.below(2) == 0 {
                None
            } else {
                Some(DepthAttachment {
                    view: h(r),
                    load: if r.below(2) == 0 { DepthLoad::Load } else { DepthLoad::Clear(s(r)) },
                    store: r.pick(STORES),
                })
            },
            reads: (0..n(r)).map(|_| h(r)).collect(),
            pass: r.u32(),
        }),
        13 => SetPipeline(h(r)),
        14 => SetBindGroup(r.u32(), h(r)),
        15 => SetVertexBuffer(r.u32(), h(r), r.u64(), r.u64()),
        16 => SetIndexBuffer(h(r), r.pick(INDEX), r.u64(), r.u64()),
        17 => SetViewport(Viewport { x: s(r), y: s(r), width: s(r), height: s(r), min_depth: s(r), max_depth: s(r) }),
        18 => SetScissor(rect(r)),
        19 => Draw(span(r), span(r)),
        20 => DrawIndexed(span(r), r.u32() as i32, span(r)),
        21 => DrawIndirect(h(r), r.u64()),
        22 => DrawIndexedIndirect(h(r), r.u64()),
        23 => EndRenderPass,
        24 => ReadTexture { texture: h(r), into: r.u64() },
        25 => Present {
            target: match r.below(3) {
                0 => PresentTarget::Surface { surface: SurfaceId(r.u32()), texture: h(r) },
                1 => PresentTarget::SharedTexture(h(r)),
                _ => PresentTarget::CompletedImage(CompletedImage {
                    texture: h(r),
                    adapter: AdapterIdentity { backend: r.u32(), vendor: r.u32(), device: r.u32() },
                    format: r.pick(FORMATS),
                    size: Size { width: r.u32(), height: r.u32() },
                    generation: r.u32(),
                    producer_completion: r.u64(),
                    consumer_release: r.u64(),
                }),
            },
        },
        26 => CreateMipTexture(h(r), texture(r), r.u32()),
        27 => WriteTextureMip(h(r), rect(r), range(r), r.u32(), r.u32(), r.u32()),
        28 => {
            let mut key = [0u8; 32];
            key.iter_mut().for_each(|b| *b = r.next() as u8);
            CreateBakedShaderModule(h(r), ShaderKey(key), Capabilities(r.u32()))
        }
        29 => SetBlendConstant(BlendConstant { red: s(r), green: s(r), blue: s(r), alpha: s(r) }),
        30 => CopyTexture { source: h(r), region: rect(r), target: h(r), x: r.u32(), y: r.u32() },
        31 => CreateComputePipeline(h(r), ComputePipelineDesc { layout: h(r), shader: h(r), entry: range(r) }),
        32 => BeginComputePass(ComputePassDesc { reads: (0..n(r)).map(|_| h(r)).collect(), writes: (0..n(r)).map(|_| h(r)).collect(), pass: r.u32() }),
        33 => SetComputePipeline(h(r)),
        34 => SetComputeBindGroup(r.u32(), h(r)),
        35 => DispatchWorkgroups(r.u32(), r.u32(), r.u32()),
        36 => DispatchWorkgroupsIndirect(h(r), r.u64()),
        37 => EndComputePass,
        38 => ReadBuffer { buffer: h(r), offset: r.u64(), size: r.u64(), into: r.u64() },
        39 => CreateTextureViewMip { handle: h(r), texture: h(r), base_mip: r.u32(), mip_count: r.u32() },
        _ => CreateAnisotropicSampler(h(r), sampler(r), r.u32() as u8),
    }
}

// Rust value to K record.
fn kh<T>(kind: Kind, x: &Handle<T>) -> k::GdHandle {
    k::GdHandle { kind: kind as u32, index: x.index, generation: x.generation }
}
fn kr(x: &ByteRange) -> k::GdByteRange {
    k::GdByteRange { offset: x.offset, length: x.length }
}
fn krect(x: &Rect) -> k::GdRect {
    k::GdRect { x: x.x, y: x.y, width: x.width, height: x.height }
}
fn kspan(x: &Span) -> k::GdSpan {
    k::GdSpan { start: x.start, end: x.end }
}
fn samples(x: SampleCount) -> u32 {
    match x {
        SampleCount::One => 1,
        SampleCount::Two => 2,
        SampleCount::Four => 4,
    }
}
fn ktex(d: &TextureDesc) -> k::GdTextureDesc {
    k::GdTextureDesc { width: d.size.width, height: d.size.height, format: d.format as u32, usage: d.usage.0, samples: samples(d.samples), layers: d.layers }
}
fn ksampler(d: &SamplerDesc) -> k::GdSamplerDesc {
    k::GdSamplerDesc {
        address: d.address as u32,
        mag: d.mag as u32,
        min: d.min as u32,
        mipmap: d.mipmap as u32,
        has_compare: d.compare.is_some() as u32,
        compare: d.compare.map_or(0, |c| c as u32),
    }
}
fn kblend(c: &BlendComponent) -> k::GdBlendComponent {
    k::GdBlendComponent { src: c.src as u32, dst: c.dst as u32, operation: c.operation as u32 }
}
fn kface(f: &StencilFace) -> k::GdStencilFace {
    k::GdStencilFace { compare: f.compare as u32, on_fail: f.fail as u32, on_depth_fail: f.depth_fail as u32, on_pass: f.pass as u32 }
}
fn kkey(key: &ShaderKey) -> k::GdShaderKey {
    let w = |i: usize| u64::from_le_bytes(key.0[i * 8..i * 8 + 8].try_into().unwrap());
    k::GdShaderKey { a: w(0), b: w(1), c: w(2), d: w(3) }
}

fn push(c: &Command, st: &mut k::GdStream, cmds: &mut [u8]) -> u32 {
    use Command::*;
    use Kind as K;
    let r = match c {
        CreateBuffer(x, d) => k::gdp_cmd_create_buffer(st, cmds, kh(K::Buffer, x), k::GdBufferDesc { size: d.size, usage: d.usage.0 }),
        CreateTexture(x, d) => k::gdp_cmd_create_texture(st, cmds, kh(K::Texture, x), &ktex(d)),
        CreateTextureView(x, t) => k::gdp_cmd_create_texture_view(st, cmds, kh(K::TextureView, x), kh(K::Texture, t)),
        CreateSampler(x, d) => k::gdp_cmd_create_sampler(st, cmds, kh(K::Sampler, x), &ksampler(d)),
        CreateShaderModule(x, src, req) => k::gdp_cmd_create_shader_module(st, cmds, kh(K::ShaderModule, x), kr(src), req.0),
        CreateBindGroupLayout(x, es) => {
            let rows: Vec<_> = es.iter().map(|e| k::GdBindingLayout { binding: e.binding, visibility: e.visibility as u32, kind: e.kind as u32 }).collect();
            k::gdp_cmd_create_bind_group_layout(st, cmds, kh(K::BindGroupLayout, x), &rows)
        }
        CreateBindGroup(x, layout, es) => {
            let rows: Vec<_> = es
                .iter()
                .map(|e| {
                    let (resource, handle, offset, size) = match &e.resource {
                        BindingResource::Buffer(b, o, s) => (0, kh(K::Buffer, b), *o, *s),
                        BindingResource::Texture(v) => (1, kh(K::TextureView, v), 0, 0),
                        BindingResource::Sampler(v) => (2, kh(K::Sampler, v), 0, 0),
                    };
                    k::GdBinding { binding: e.binding, resource, handle, offset, size }
                })
                .collect();
            k::gdp_cmd_create_bind_group(st, cmds, kh(K::BindGroup, x), kh(K::BindGroupLayout, layout), &rows)
        }
        CreatePipelineLayout(x, gs) => {
            let rows: Vec<_> = gs.iter().map(|g| kh(K::BindGroupLayout, g)).collect();
            k::gdp_cmd_create_pipeline_layout(st, cmds, kh(K::PipelineLayout, x), &rows)
        }
        CreateRenderPipeline(x, d) => {
            let vertices: Vec<_> = d.vertices.iter().map(|v| k::GdVertexLayout { stride: v.stride, step: v.step as u32, attributes: v.attributes.len() as u32 }).collect();
            let attributes: Vec<_> = d.vertices.iter().flat_map(|v| &v.attributes).map(|a| k::GdVertexAttribute { format: a.format as u32, offset: a.offset, location: a.location }).collect();
            let targets: Vec<_> = d
                .targets
                .iter()
                .map(|t| {
                    let b = t.blend.clone();
                    k::GdColorTarget {
                        format: t.format as u32,
                        has_blend: b.is_some() as u32,
                        color: b.as_ref().map_or(Default::default(), |b| kblend(&b.color)),
                        alpha: b.as_ref().map_or(Default::default(), |b| kblend(&b.alpha)),
                        write_mask: t.write_mask,
                    }
                })
                .collect();
            let depth = d.depth.as_ref().map_or(Default::default(), |z| k::GdDepthState {
                format: z.format as u32,
                write: z.write as u32,
                compare: z.compare as u32,
                front: kface(&z.stencil.front),
                back: kface(&z.stencil.back),
                read_mask: z.stencil.read_mask,
                write_mask: z.stencil.write_mask,
                bias_constant: z.bias_constant,
                bias_slope: z.bias_slope.0,
            });
            let desc = k::GdPipelineDesc {
                layout: kh(K::PipelineLayout, &d.layout),
                shader: kh(K::ShaderModule, &d.shader),
                vertex_entry: kr(&d.vertex_entry),
                has_fragment: d.fragment_entry.is_some() as u32,
                fragment_entry: d.fragment_entry.as_ref().map_or(Default::default(), kr),
                has_depth: d.depth.is_some() as u32,
                depth,
                topology: d.topology as u32,
                has_strip: d.strip_index.is_some() as u32,
                strip_index: d.strip_index.map_or(0, |x| x as u32),
                samples: samples(d.samples),
                cull: d.cull as u32,
                front: d.front as u32,
            };
            k::gdp_cmd_create_render_pipeline(st, cmds, kh(K::RenderPipeline, x), &desc, &vertices, &attributes, &targets)
        }
        Destroy(kind, x) => k::gdp_cmd_destroy(st, cmds, kh(*kind, x)),
        WriteBuffer { buffer, offset, bytes } => k::gdp_cmd_write_buffer(st, cmds, kh(K::Buffer, buffer), *offset, kr(bytes)),
        WriteTexture(t, re, b, row, layer) => k::gdp_cmd_write_texture(st, cmds, kh(K::Texture, t), krect(re), kr(b), *row, *layer),
        BeginRenderPass(p) => {
            let colors: Vec<_> = p
                .colors
                .iter()
                .map(|c| {
                    let (load, v) = match &c.load {
                        ColorLoad::Load => (0, [0; 4]),
                        ColorLoad::Clear(v) => (1, v.map(|x| x.0)),
                    };
                    k::GdColorAttachment {
                        view: kh(K::TextureView, &c.view),
                        has_resolve: c.resolve.is_some() as u32,
                        resolve: c.resolve.as_ref().map_or(Default::default(), |x| kh(K::TextureView, x)),
                        load,
                        red: v[0],
                        green: v[1],
                        blue: v[2],
                        alpha: v[3],
                        store: c.store as u32,
                    }
                })
                .collect();
            let depth = p.depth.as_ref().map_or(Default::default(), |z| {
                let (load, clear) = match z.load {
                    DepthLoad::Load => (0, 0),
                    DepthLoad::Clear(v) => (1, v.0),
                };
                k::GdDepthAttachment { view: kh(K::TextureView, &z.view), load, clear, store: z.store as u32 }
            });
            let reads: Vec<_> = p.reads.iter().map(|x| kh(K::Texture, x)).collect();
            k::gdp_cmd_begin_render_pass(st, cmds, &colors, p.depth.is_some() as u32, &depth, &reads, p.pass)
        }
        SetPipeline(x) => k::gdp_cmd_set_pipeline(st, cmds, kh(K::RenderPipeline, x)),
        SetBindGroup(i, x) => k::gdp_cmd_set_bind_group(st, cmds, *i, kh(K::BindGroup, x)),
        SetVertexBuffer(slot, b, o, s) => k::gdp_cmd_set_vertex_buffer(st, cmds, *slot, kh(K::Buffer, b), *o, *s),
        SetIndexBuffer(b, f, o, s) => k::gdp_cmd_set_index_buffer(st, cmds, kh(K::Buffer, b), *f as u32, *o, *s),
        SetViewport(v) => k::gdp_cmd_set_viewport(st, cmds, &k::GdViewport { x: v.x.0, y: v.y.0, width: v.width.0, height: v.height.0, min_depth: v.min_depth.0, max_depth: v.max_depth.0 }),
        SetScissor(re) => k::gdp_cmd_set_scissor(st, cmds, krect(re)),
        Draw(v, i) => k::gdp_cmd_draw(st, cmds, kspan(v), kspan(i)),
        DrawIndexed(ix, base, i) => k::gdp_cmd_draw_indexed(st, cmds, kspan(ix), *base, kspan(i)),
        DrawIndirect(b, o) => k::gdp_cmd_draw_indirect(st, cmds, kh(K::Buffer, b), *o),
        DrawIndexedIndirect(b, o) => k::gdp_cmd_draw_indexed_indirect(st, cmds, kh(K::Buffer, b), *o),
        EndRenderPass => k::gdp_cmd_end_render_pass(st, cmds),
        ReadTexture { texture, into } => k::gdp_cmd_read_texture(st, cmds, kh(K::Texture, texture), *into),
        Present { target } => {
            let mut p = k::GdPresent::default();
            match target {
                PresentTarget::Surface { surface, texture } => {
                    p.surface = surface.0;
                    p.texture = kh(K::Texture, texture);
                }
                PresentTarget::SharedTexture(t) => {
                    p.target = 1;
                    p.texture = kh(K::Texture, t);
                }
                PresentTarget::CompletedImage(i) => {
                    p = k::GdPresent {
                        target: 2,
                        surface: 0,
                        texture: kh(K::Texture, &i.texture),
                        backend: i.adapter.backend,
                        vendor: i.adapter.vendor,
                        device: i.adapter.device,
                        format: i.format as u32,
                        width: i.size.width,
                        height: i.size.height,
                        generation: i.generation,
                        producer_completion: i.producer_completion,
                        consumer_release: i.consumer_release,
                    }
                }
            }
            k::gdp_cmd_present(st, cmds, &p)
        }
        CreateMipTexture(x, d, levels) => k::gdp_cmd_create_mip_texture(st, cmds, kh(K::Texture, x), &ktex(d), *levels),
        WriteTextureMip(t, re, b, row, layer, mip) => k::gdp_cmd_write_texture_mip(st, cmds, kh(K::Texture, t), krect(re), kr(b), *row, *layer, *mip),
        CreateBakedShaderModule(x, key, req) => k::gdp_cmd_create_baked_shader_module(st, cmds, kh(K::ShaderModule, x), &kkey(key), req.0),
        SetBlendConstant(b) => k::gdp_cmd_set_blend_constant(st, cmds, k::GdBlendConstant { red: b.red.0, green: b.green.0, blue: b.blue.0, alpha: b.alpha.0 }),
        CopyTexture { source, region, target, x, y } => k::gdp_cmd_copy_texture(st, cmds, kh(K::Texture, source), krect(region), kh(K::Texture, target), *x, *y),
        CreateComputePipeline(x, d) => k::gdp_cmd_create_compute_pipeline(
            st,
            cmds,
            kh(K::ComputePipeline, x),
            &k::GdComputePipelineDesc { layout: kh(K::PipelineLayout, &d.layout), shader: kh(K::ShaderModule, &d.shader), entry: kr(&d.entry) },
        ),
        BeginComputePass(p) => {
            let reads: Vec<_> = p.reads.iter().map(|x| kh(K::TextureView, x)).collect();
            let writes: Vec<_> = p.writes.iter().map(|x| kh(K::TextureView, x)).collect();
            k::gdp_cmd_begin_compute_pass(st, cmds, &reads, &writes, p.pass)
        }
        SetComputePipeline(x) => k::gdp_cmd_set_compute_pipeline(st, cmds, kh(K::ComputePipeline, x)),
        SetComputeBindGroup(i, x) => k::gdp_cmd_set_compute_bind_group(st, cmds, *i, kh(K::BindGroup, x)),
        DispatchWorkgroups(x, y, z) => k::gdp_cmd_dispatch_workgroups(st, cmds, *x, *y, *z),
        DispatchWorkgroupsIndirect(b, o) => k::gdp_cmd_dispatch_workgroups_indirect(st, cmds, kh(K::Buffer, b), *o),
        EndComputePass => k::gdp_cmd_end_compute_pass(st, cmds),
        ReadBuffer { buffer, offset, size, into } => k::gdp_cmd_read_buffer(st, cmds, kh(K::Buffer, buffer), *offset, *size, *into),
        CreateTextureViewMip { handle, texture, base_mip, mip_count } => {
            k::gdp_cmd_create_texture_view_mip(st, cmds, kh(K::TextureView, handle), kh(K::Texture, texture), *base_mip, *mip_count)
        }
        CreateAnisotropicSampler(x, d, a) => k::gdp_cmd_create_anisotropic_sampler(st, cmds, kh(K::Sampler, x), &ksampler(d), *a as u32),
    };
    r.expect("K precondition")
}

fn tag(c: &Command) -> u32 {
    let b = encode(&Frame { commands: vec![c.clone()], bytes: vec![] });
    u32::from_le_bytes(b[16..20].try_into().unwrap())
}

fn finish(st: &mut k::GdStream, cmds: &[u8], bytes: &[u8], live: bool) -> Vec<u8> {
    let mut out = vec![0u8; k::gdp_stream_size(&*st).unwrap() as usize];
    if !out.is_empty() {
        let mut short = vec![0u8; out.len() - 1];
        assert_eq!(k::gdp_stream_finish(st, cmds, bytes, &mut short, live).unwrap(), 112);
    }
    assert_eq!(k::gdp_stream_finish(st, cmds, bytes, &mut out, live).unwrap(), 0);
    out
}

fn commands(r: &mut Rng) -> (usize, usize, [usize; 41]) {
    // Rust's own corpus: every command and nested field example.
    let corpus = frame_corpus();
    let mut examples = vec![];
    for line in corpus.lines() {
        let b: Vec<u8> = (0..line.len()).step_by(2).map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap()).collect();
        examples.extend(decode(&b[4..]).unwrap().commands);
    }
    let mut seen = [0usize; 41];
    let mut frames = 0;
    let mut single = 0;
    let total = examples.len() + 200_000;
    for case in 0..total {
        let c = if case < examples.len() { examples[case].clone() } else { command(r) };
        seen[tag(&c) as usize] += 1;
        // Exact fit and one byte short.
        let exact = encode(&Frame { commands: vec![c.clone()], bytes: vec![] }).len() - 32;
        let mut st = k::gdp_stream_new().unwrap();
        let mut short = vec![0u8; exact - 1];
        assert_eq!(push(&c, &mut st, &mut short), 112, "{c:?}");
        assert_eq!(st, k::gdp_stream_new().unwrap());
        let mut fit = vec![0u8; exact];
        assert_eq!(push(&c, &mut st, &mut fit), 0, "{c:?}");
        assert_eq!(st.used as usize, exact, "{c:?}");
        single += 1;
    }
    // Frames of several commands and an arena, written as the renderer's
    // Writer writes them, finished whole and live.
    for f in 0..20_000 {
        let mut cmds_k = vec![0u8; 1 << 16];
        let mut arena_k = vec![0u8; 1 << 12];
        let mut st = k::gdp_stream_new().unwrap();
        let mut frame = Frame { commands: vec![], bytes: vec![] };
        let mut written = 0u64;
        for _ in 0..r.below(24) {
            if r.below(4) == 0 {
                let data: Vec<u8> = (0..r.below(9)).map(|_| r.next() as u8).collect();
                let buffer: Handle<exact_gpu_device::Buffer> = h(r);
                let offset = r.u64();
                // Writer::write
                if !data.is_empty() {
                    let at = frame.bytes.len() as u32;
                    frame.bytes.extend(&data);
                    frame.commands.push(Command::WriteBuffer { buffer, offset, bytes: ByteRange { offset: at, length: data.len() as u32 } });
                    written += data.len() as u64;
                }
                assert_eq!(k::gdp_stream_write(&mut st, &mut cmds_k, &mut arena_k, kh(Kind::Buffer, &buffer), offset, &data).unwrap(), 0);
            } else if r.below(8) == 0 {
                let data: Vec<u8> = (0..r.below(9)).map(|_| r.next() as u8).collect();
                let mut got = k::GdByteRange::default();
                assert_eq!(k::gdp_stream_bytes(&mut st, &mut arena_k, &data, &mut got).unwrap(), 0);
                assert_eq!((got.offset as usize, got.length as usize), (frame.bytes.len(), data.len()));
                frame.bytes.extend(&data);
            } else {
                let c = if r.below(3) == 0 {
                    // A rewound command leaves no trace.
                    let mark = st;
                    let c = command(r);
                    assert_eq!(push(&c, &mut st, &mut cmds_k), 0);
                    assert!(k::gdp_stream_rewind(&mut st, &mark).unwrap());
                    command(r)
                } else {
                    command(r)
                };
                assert_eq!(push(&c, &mut st, &mut cmds_k), 0);
                frame.commands.push(c);
            }
        }
        assert_eq!(st.written, written);
        let mut live = vec![];
        frame.encode_live(&mut live);
        let mut copy = st;
        if finish(&mut copy, &cmds_k, &arena_k, false) != encode(&frame) {
            panic!("frame {f} differs from encode: {frame:?}");
        }
        let mut copy = st;
        assert!(finish(&mut copy, &cmds_k, &arena_k, true) == live, "frame {f} differs from encode_live");
        assert_eq!(push(&Command::EndRenderPass, &mut copy, &mut cmds_k), 115);
        frames += 1;
    }
    (single, frames, seen)
}

// The validator's answers through frames built from these operations.
const OP_KINDS: [Kind; 6] = [Kind::Buffer, Kind::Texture, Kind::Sampler, Kind::ShaderModule, Kind::BindGroupLayout, Kind::PipelineLayout];

fn create(kind: Kind, x: Handle<()>) -> Command {
    match kind {
        Kind::Buffer => Command::CreateBuffer(Handle::new(x.index, x.generation), BufferDesc { size: 16, usage: BufferUsage(BufferUsage::COPY_DST.0 | BufferUsage::UNIFORM.0) }),
        Kind::Texture => Command::CreateTexture(
            Handle::new(x.index, x.generation),
            TextureDesc { size: Size { width: 4, height: 4 }, format: Format::Rgba8Unorm, usage: TextureUsage(TextureUsage::TEXTURE_BINDING.0 | TextureUsage::COPY_DST.0), samples: SampleCount::One, layers: 0 },
        ),
        Kind::Sampler => Command::CreateSampler(Handle::new(x.index, x.generation), SamplerDesc { address: AddressMode::ClampToEdge, mag: Filter::Linear, min: Filter::Linear, mipmap: Filter::Linear, compare: None }),
        Kind::ShaderModule => Command::CreateShaderModule(Handle::new(x.index, x.generation), ByteRange { offset: 0, length: 4 }, Capabilities(0)),
        Kind::BindGroupLayout => Command::CreateBindGroupLayout(Handle::new(x.index, x.generation), vec![]),
        _ => Command::CreatePipelineLayout(Handle::new(x.index, x.generation), vec![]),
    }
}

struct Table {
    t: k::GdHandles,
    rows: Vec<k::GdHandleSlot>,
    grown: usize,
}
impl Table {
    fn create(&mut self, x: k::GdHandle, value: u32) -> u32 {
        loop {
            let code = k::gdp_handle_create(&mut self.t, &mut self.rows, x, value).unwrap();
            if code != 112 {
                return code;
            }
            let mut into = vec![k::GdHandleSlot::default(); self.rows.len() * 2 + 1];
            assert!(k::gdp_handles_grow(&mut self.t, &self.rows, &mut into).unwrap());
            self.rows = into;
            self.grown += 1;
        }
    }
}

fn text(code: u32, x: k::GdHandle, generation: u32, later: bool) -> String {
    let mut dst = vec![0u8; 128];
    let n = k::gdp_handle_text(&mut dst, code, x, generation, later).unwrap() as usize;
    String::from_utf8(dst[..n].to_vec()).unwrap()
}

fn handles(r: &mut Rng) -> (usize, usize, BTreeMap<String, usize>) {
    let mut generation = 1u32;
    let mut table = ResourceTable::new(generation, Capabilities(u32::MAX));
    let mut kt = Table { t: k::gdp_handles_new(generation, 0).unwrap(), rows: vec![k::GdHandleSlot::default(); 2], grown: 0 };
    let mut frame = Frame { commands: vec![], bytes: b"abcd".to_vec() };
    let mut ops = 0;
    let mut outcomes = BTreeMap::new();
    for _ in 0..300_000 {
        let kind = OP_KINDS[r.below(6) as usize];
        let index = r.below(12) as u32;
        let gen = if r.below(16) == 0 { generation.wrapping_add(1) } else { generation };
        let x: Handle<()> = Handle::new(index, gen);
        let kx = kh(kind, &x);
        let op = r.below(20);
        let (cmds, k_code): (Vec<Command>, u32) = match op {
            0..=6 => (vec![create(kind, x)], kt.create(kx, index)),
            7..=10 => (vec![Command::Destroy(kind, x)], k::gdp_handle_release(&mut kt.t, &mut kt.rows, kx).unwrap()),
            11..=13 => {
                let kx = kh(Kind::Buffer, &x);
                (
                    vec![Command::WriteBuffer { buffer: Handle::new(index, gen), offset: 0, bytes: ByteRange { offset: 0, length: 4 } }],
                    k::gdp_handle_check(kt.t, &kt.rows, kx).unwrap(),
                )
            }
            14..=15 => {
                let new: Handle<()> = Handle::new(r.below(12) as u32, gen);
                let kn = kh(kind, &new);
                let old = Handle::new(index, generation);
                let ko = kh(kind, &old);
                // Grow first so the replacement never stops for room.
                while k::gdp_handle_creatable(kt.t, &kt.rows, kn).unwrap() == 112 {
                    let mut into = vec![k::GdHandleSlot::default(); kt.rows.len() * 2 + 1];
                    assert!(k::gdp_handles_grow(&mut kt.t, &kt.rows, &mut into).unwrap());
                    kt.rows = into;
                    kt.grown += 1;
                }
                (vec![Command::Destroy(kind, old), create(kind, new)], k::gdp_handle_replace(&mut kt.t, &mut kt.rows, ko, kn, 0).unwrap())
            }
            16..=17 => {
                // The frame is submitted: commit what validated.
                let changes = validate(&frame, &table).expect("the frame so far validated");
                table.commit(changes);
                assert!(k::gdp_handles_commit(&mut kt.t, &mut kt.rows).unwrap());
                frame.commands.clear();
                *outcomes.entry("commit".into()).or_default() += 1;
                continue;
            }
            18 => {
                frame.commands.clear();
                assert!(k::gdp_handles_cancel(&mut kt.t, &mut kt.rows).unwrap());
                *outcomes.entry("cancel".into()).or_default() += 1;
                continue;
            }
            _ => {
                if r.below(8) != 0 {
                    continue;
                }
                generation = generation.wrapping_add(1 + r.below(2) as u32);
                table = ResourceTable::new(generation, Capabilities(u32::MAX));
                assert!(k::gdp_handles_reset(&mut kt.t, &mut kt.rows, generation, 0).unwrap());
                frame.commands.clear();
                *outcomes.entry("reset".into()).or_default() += 1;
                continue;
            }
        };
        ops += 1;
        let base = frame.commands.len();
        let mut trial = frame.clone();
        trial.commands.extend(cmds.iter().cloned());
        match validate(&trial, &table) {
            Ok(_) => {
                assert_eq!(k_code, 0, "K refused what Rust accepts: {cmds:?} in {:?}", frame.commands);
                frame = trial;
                *outcomes.entry("accepted".into()).or_default() += 1;
            }
            Err(e) => {
                let at = e.command_index as usize;
                assert!(at >= base, "an accepted prefix was refused: {e:?}");
                assert_ne!(k_code, 0, "K accepted what Rust refuses: {cmds:?}: {}", e.reason);
                let named = match &cmds[at - base] {
                    Command::Destroy(kd, y) => kh(*kd, y),
                    Command::WriteBuffer { buffer, .. } => kh(Kind::Buffer, buffer),
                    c => {
                        let (kd, y) = created(c);
                        kh(kd, &y)
                    }
                };
                let later = trial.commands[at + 1..].iter().any(|c| create_key(c) == Some((kind_of(named.kind), named.index)));
                let words = text(k_code, named, generation, later);
                assert_eq!(words, e.reason, "{cmds:?}");
                *outcomes.entry(format!("refused {k_code}{}", if later { " before creation" } else { "" })).or_default() += 1;
            }
        }
        // Long frames are submitted.
        if frame.commands.len() > 16 {
            table.commit(validate(&frame, &table).unwrap());
            assert!(k::gdp_handles_commit(&mut kt.t, &mut kt.rows).unwrap());
            frame.commands.clear();
        }
    }
    (ops, kt.grown, outcomes)
}

fn kind_of(k: u32) -> Kind {
    KINDS[k as usize]
}

fn created(c: &Command) -> (Kind, Handle<()>) {
    let x = |i: u32, g: u32| Handle::new(i, g);
    match c {
        Command::CreateBuffer(y, _) => (Kind::Buffer, x(y.index, y.generation)),
        Command::CreateTexture(y, _) => (Kind::Texture, x(y.index, y.generation)),
        Command::CreateSampler(y, _) => (Kind::Sampler, x(y.index, y.generation)),
        Command::CreateShaderModule(y, _, _) => (Kind::ShaderModule, x(y.index, y.generation)),
        Command::CreateBindGroupLayout(y, _) => (Kind::BindGroupLayout, x(y.index, y.generation)),
        Command::CreatePipelineLayout(y, _) => (Kind::PipelineLayout, x(y.index, y.generation)),
        c => panic!("not a creation: {c:?}"),
    }
}

fn keys(r: &mut Rng) -> (usize, usize) {
    let key = |r: &mut Rng| {
        let mut b = [0u8; 32];
        // Few distinct bytes, so keys often share long prefixes.
        b.iter_mut().for_each(|x| *x = [0u8, 1, 0x7f, 0x80, 0xff][r.below(5) as usize]);
        if r.below(2) == 0 {
            b[..28].fill(0);
        }
        ShaderKey(b)
    };
    let mut compared = 0;
    for _ in 0..200_000 {
        let (a, b) = (key(r), key(r));
        let want = a.cmp(&b) as i32 + 1;
        assert_eq!(k::gdp_shader_key_order(&kkey(&a), &kkey(&b)).unwrap() as i32, want, "{a:?} {b:?}");
        assert_eq!(k::gdp_shader_key_same(&kkey(&a), &kkey(&b)).unwrap(), a == b);
        let mut wire = [0u8; 32];
        assert_eq!(k::gdp_shader_key_put(&mut wire, 0, &kkey(&a)).unwrap(), 32);
        assert_eq!(wire, a.0);
        assert_eq!(kkey(&a), k::gdp_shader_key_from(&a.0).unwrap());
        compared += 1;
    }
    // A module table's rows follow the BTreeMap's order, through rebuilds.
    let mut rebuilt = 0;
    for _ in 0..2_000 {
        let mut generation = 1u32;
        let mut t = k::gdp_handles_new(generation, 0).unwrap();
        let mut slots = vec![k::GdHandleSlot::default(); 256];
        let mut m = k::gdp_shader_modules_new(generation).unwrap();
        let mut rows = vec![k::GdShaderModule::default(); 64];
        let mut model: BTreeMap<ShaderKey, u32> = BTreeMap::new();
        for step in 0..48u32 {
            let kk = key(r);
            if r.below(10) == 0 {
                generation += 1;
                assert!(k::gdp_handles_reset(&mut t, &mut slots, generation, 0).unwrap());
                assert!(k::gdp_shader_modules_rebuild(&mut m, generation).unwrap());
                rebuilt += 1;
                // Selection after a rebuild walks the same keys in order.
                let order: Vec<ShaderKey> = model.keys().cloned().collect();
                for (i, want) in order.iter().enumerate() {
                    assert_eq!(k::gdp_shader_modules_key(m, &rows, i as u32).unwrap(), kkey(want));
                    let module = k::GdHandle { kind: 4, index: 1000 + i as u32, generation };
                    assert_eq!(k::gdp_handle_create(&mut t, &mut slots, module, 0).unwrap(), 0);
                    assert_eq!(k::gdp_shader_modules_bind(&mut m, &mut rows, &kkey(want), module).unwrap(), 0);
                    model.insert(want.clone(), module.index);
                }
                assert!(k::gdp_handles_commit(&mut t, &mut slots).unwrap());
                continue;
            }
            let module = k::GdHandle { kind: 4, index: step, generation };
            assert_eq!(k::gdp_handle_create(&mut t, &mut slots, module, 0).unwrap(), 0);
            let code = k::gdp_shader_modules_bind(&mut m, &mut rows, &kkey(&kk), module).unwrap();
            match model.get(&kk) {
                None => {
                    assert_eq!(code, 0);
                    model.insert(kk.clone(), step);
                }
                Some(_) => assert_eq!(code, 41),
            }
            let mut got = k::GdHandle::default();
            assert_eq!(k::gdp_shader_modules_module(m, &rows, t, &slots, &kkey(&kk), &mut got).unwrap(), 0);
            assert_eq!(got.index, model[&kk]);
        }
        assert_eq!(m.count as usize, model.len());
    }
    (compared, rebuilt)
}

// The renderer's emit pattern for one frame of draws: a uniform write,
// two bind groups, vertex and index buffers and an indexed draw per
// draw. Rust builds the Frame as Writer does and encodes it; K pushes
// into its stream and finishes it. Both outputs are compared first.
fn bench() {
    const DRAWS: u32 = 1000;
    let data = [7u8; 64];
    let hb = |i: u32| Handle::<exact_gpu_device::Buffer>::new(i, 1);
    let hg = |i: u32| Handle::<BindGroup>::new(i, 1);
    let rust = || {
        let mut f = Frame { commands: Vec::new(), bytes: Vec::new() };
        for d in 0..DRAWS {
            let at = f.bytes.len() as u32;
            f.bytes.extend_from_slice(&data);
            f.commands.push(Command::WriteBuffer { buffer: hb(1), offset: 0, bytes: ByteRange { offset: at, length: 64 } });
            f.commands.push(Command::SetPipeline(Handle::new(d % 8, 1)));
            f.commands.push(Command::SetBindGroup(0, hg(2)));
            f.commands.push(Command::SetBindGroup(1, hg(3 + d % 4)));
            f.commands.push(Command::SetVertexBuffer(0, hb(10 + d), 0, 4096));
            f.commands.push(Command::SetIndexBuffer(hb(5000 + d), IndexFormat::Uint16, 0, 1024));
            f.commands.push(Command::DrawIndexed(Span { start: 0, end: 512 }, 0, Span { start: 0, end: 1 }));
        }
        encode(&f)
    };
    let mut cmds = vec![0u8; 1 << 20];
    let mut arena = vec![0u8; 1 << 17];
    let mut frame = vec![0u8; 1 << 20];
    let kb = |i: u32| k::GdHandle { kind: 0, index: i, generation: 1 };
    let kg = |i: u32| k::GdHandle { kind: 6, index: i, generation: 1 };
    let mut kpath = |frame: &mut Vec<u8>| -> usize {
        let mut s = k::gdp_stream_new().unwrap();
        for d in 0..DRAWS {
            assert_eq!(k::gdp_stream_write(&mut s, &mut cmds, &mut arena, kb(1), 0, &data).unwrap(), 0);
            assert_eq!(k::gdp_cmd_set_pipeline(&mut s, &mut cmds, k::GdHandle { kind: 8, index: d % 8, generation: 1 }).unwrap(), 0);
            assert_eq!(k::gdp_cmd_set_bind_group(&mut s, &mut cmds, 0, kg(2)).unwrap(), 0);
            assert_eq!(k::gdp_cmd_set_bind_group(&mut s, &mut cmds, 1, kg(3 + d % 4)).unwrap(), 0);
            assert_eq!(k::gdp_cmd_set_vertex_buffer(&mut s, &mut cmds, 0, kb(10 + d), 0, 4096).unwrap(), 0);
            assert_eq!(k::gdp_cmd_set_index_buffer(&mut s, &mut cmds, kb(5000 + d), 0, 0, 1024).unwrap(), 0);
            assert_eq!(k::gdp_cmd_draw_indexed(&mut s, &mut cmds, k::GdSpan { start: 0, end: 512 }, 0, k::GdSpan { start: 0, end: 1 }).unwrap(), 0);
        }
        let n = k::gdp_stream_size(&s).unwrap() as usize;
        assert_eq!(k::gdp_stream_finish(&mut s, &cmds, &arena, frame, false).unwrap(), 0);
        n
    };
    let want = rust();
    let n = kpath(&mut frame);
    assert!(frame[..n] == want[..], "K frame differs from Rust");
    const REPS: u32 = 200;
    println!("bench: {DRAWS} draws, {} commands, {} bytes per frame, {REPS} frames per sample", DRAWS * 7, want.len());
    println!("| Round | First | Rust ns per frame | K ns per frame |");
    for round in 0..7 {
        let mut t = [0u128; 2];
        for side in [round % 2, 1 - round % 2] {
            let start = std::time::Instant::now();
            for _ in 0..REPS {
                if side == 0 {
                    std::hint::black_box(rust());
                } else {
                    std::hint::black_box(kpath(&mut frame));
                }
            }
            t[side] = start.elapsed().as_nanos() / REPS as u128;
        }
        println!("| {round} | {} | {} | {} |", if round % 2 == 0 { "Rust" } else { "K" }, t[0], t[1]);
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        return bench();
    }
    let mut r = Rng(0x5eed_0f_9d_5ba3d);
    let (single, frames, seen) = commands(&mut r);
    assert!(seen.iter().all(|&n| n > 0), "a command was never pushed: {seen:?}");
    println!("commands: {single} single commands of all {} variants at exact and short loans, {frames} frames equal to encode and encode_live", seen.len());
    let (ops, grown, outcomes) = handles(&mut r);
    println!("handles: {ops} operations answered as Rust's validator answers ({outcomes:?}); rows grew {grown} times");
    let (compared, rebuilt) = keys(&mut r);
    println!("keys: {compared} key pairs ordered as Rust orders them; {rebuilt} rebuilds kept the key order");
}
