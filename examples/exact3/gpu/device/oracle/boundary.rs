// Inputs only. vectors.rs computes both ordinary and whole answers with the stock crate.
use exact_gpu_device::{Command::*, *};
fn h<T>(n: u32) -> Handle<T> {
    Handle::new(n, 1)
}
fn tex(usage: u32) -> TextureDesc {
    TextureDesc {
        size: Size {
            width: 4,
            height: 4,
        },
        format: Format::Rgba8Unorm,
        usage: TextureUsage(usage),
        samples: SampleCount::One,
        layers: 0,
    }
}
fn pass() -> PassDesc {
    PassDesc {
        colors: vec![],
        depth: None,
        reads: vec![],
        pass: 0,
    }
}
fn color(i: u32) -> ColorAttachment {
    ColorAttachment {
        view: h(i),
        resolve: None,
        load: ColorLoad::Load,
        store: Store::Store,
    }
}
fn cp() -> Command {
    BeginComputePass(ComputePassDesc {
        reads: vec![],
        writes: vec![],
        pass: 0,
    })
}
fn layout(binding: u32, kind: BindingKind) -> BindingLayout {
    BindingLayout {
        binding,
        kind,
        visibility: Stages::Compute,
    }
}
fn b(binding: u32, resource: BindingResource) -> Binding {
    Binding { binding, resource }
}
const TEXT: ByteRange = ByteRange {
    offset: 0,
    length: 1,
};
fn buffer(usage: u32) -> Command {
    CreateBuffer(
        h(0),
        BufferDesc {
            size: 64,
            usage: BufferUsage(usage),
        },
    )
}
fn shader() -> Command {
    CreateShaderModule(h(0), TEXT, Capabilities(0))
}
fn pipeline() -> PipelineDesc {
    PipelineDesc {
        layout: h(0),
        shader: h(0),
        vertex_entry: TEXT,
        fragment_entry: Some(TEXT),
        vertices: vec![],
        targets: vec![ColorTarget {
            format: Format::Rgba8Unorm,
            blend: None,
            write_mask: 15,
        }],
        depth: None,
        topology: Topology::TriangleList,
        strip_index: None,
        samples: SampleCount::One,
        cull: Cull::None,
        front: FrontFace::Ccw,
    }
}
fn compute(groups: Vec<Handle<BindGroupLayout>>) -> Vec<Command> {
    vec![
        shader(),
        CreatePipelineLayout(h(0), groups),
        CreateComputePipeline(
            h(0),
            ComputePipelineDesc {
                layout: h(0),
                shader: h(0),
                entry: TEXT,
            },
        ),
        cp(),
        SetComputePipeline(h(0)),
    ]
}
fn packet(name: &str, cmds: Vec<Command>) -> (u8, Vec<u8>) {
    let native = name.starts_with("native/");
    let mut v = [1u32, if native { 2048 } else { 0 }, 0, 0, 0, 0, 1, 7, 0]
        .map(u32::to_le_bytes)
        .concat();
    if name == "image" {
        v[8..24].copy_from_slice(&[1u32, 1, 2, 3].map(u32::to_le_bytes).concat());
    }
    let data = encode(&Frame {
        commands: cmds,
        bytes: vec![if name == "utf8" { 255 } else { 97 }; 64],
    });
    super::push(&mut v, data.len() as u32);
    v.extend(data);
    (if native { 7 } else { 3 }, v)
}
pub fn cases(mut emit: impl FnMut(u8, &str, Vec<u8>)) {
    let mut add = |name: &str, cmds: Vec<Command>| {
        let (kind, v) = packet(name, cmds);
        emit(kind, name, v);
    };
    for usage in [0, 1, 127, 128, u32::MAX] {
        add("buffer-mask", vec![buffer(usage)]);
    }
    for usage in [0, 1, 16, 63, 64, u32::MAX] {
        add("texture-mask", vec![CreateTexture(h(0), tex(usage))]);
    }
    for size in [0, 1, 4, 60, 64, 68, u64::MAX - 3] {
        for offset in [0, 1, 4, 1 << 32, u64::MAX - 3] {
            add(
                "read-buffer",
                vec![
                    buffer(1),
                    ReadBuffer {
                        buffer: h(0),
                        offset,
                        size,
                        into: 0,
                    },
                ],
            );
        }
    }
    add("utf8", vec![shader()]);
    for n in [0, 1, 2, 16, 17, 255] {
        add(
            "anisotropy",
            vec![CreateAnisotropicSampler(
                h(0),
                SamplerDesc {
                    address: AddressMode::Repeat,
                    mag: Filter::Linear,
                    min: Filter::Linear,
                    mipmap: Filter::Linear,
                    compare: None,
                },
                n,
            )],
        );
    }
    add(
        "baked",
        vec![CreateBakedShaderModule(
            h(0),
            ShaderKey([7; 32]),
            Capabilities(0),
        )],
    );
    add(
        "native/baked",
        vec![CreateBakedShaderModule(
            h(0),
            ShaderKey([7; 32]),
            Capabilities(0),
        )],
    );
    add("unclosed", vec![BeginRenderPass(pass())]);
    add("stale", vec![Destroy(Kind::Buffer, Handle::new(0, 0))]);
    for n in [0, 1, 3, 4, 31, 32, 33, u32::MAX] {
        for width in [4, 1 << 31] {
            let mut d = tex(8);
            d.size.width = width;
            add("mip-levels", vec![CreateMipTexture(h(0), d, n)]);
        }
    }
    for n in [0, 1, 4, 5, u32::MAX] {
        for (width, height) in [(1, n), (n, 1)] {
            add(
                "scissor",
                vec![
                    CreateTexture(h(0), tex(8)),
                    CreateTextureView(h(0), h(0)),
                    BeginRenderPass(PassDesc {
                        colors: vec![color(0)],
                        ..pass()
                    }),
                    SetScissor(Rect {
                        x: 0,
                        y: 0,
                        width,
                        height,
                    }),
                    EndRenderPass,
                ],
            );
        }
    }
    let one = Scalar::new(1.0);
    let zero = Scalar(0);
    for f in [
        0, 1, 0x80000000, 0x3f800000, 0x3f800001, 0x7f800000, 0xff800000, 0x7fc00000,
    ] {
        for i in 0..7 {
            let mut a = [zero, zero, one, one, zero, one];
            if i == 6 {
                a[4] = Scalar(f);
                a[5] = Scalar(f);
            } else {
                a[i] = Scalar(f);
            }
            let [x, y, width, height, min_depth, max_depth] = a;
            add(
                "viewport",
                vec![
                    BeginRenderPass(pass()),
                    SetViewport(Viewport {
                        x,
                        y,
                        width,
                        height,
                        min_depth,
                        max_depth,
                    }),
                    EndRenderPass,
                ],
            );
        }
    }
    add(
        "texture-write",
        vec![
            CreateTexture(h(0), tex(1)),
            WriteTexture(
                h(0),
                Rect {
                    x: 0,
                    y: 0,
                    width: 1,
                    height: 1,
                },
                TEXT,
                4,
                0,
            ),
        ],
    );
    for target in [
        PresentTarget::SharedTexture(h(0)),
        PresentTarget::Surface {
            texture: h(0),
            surface: SurfaceId(7),
        },
    ] {
        add(
            "present-usage",
            vec![CreateTexture(h(0), tex(2)), Present { target }],
        );
    }
    for i in 0..9 {
        let mut p = pipeline();
        let mut depth = DepthState {
            format: Format::Depth32Float,
            write: true,
            compare: Compare::Always,
            stencil: Default::default(),
            bias_constant: 0,
            bias_slope: zero,
        };
        match i {
            0 => p.fragment_entry = None,
            1 => p.strip_index = Some(IndexFormat::Uint16),
            2 => depth.bias_slope = Scalar::new(f32::NAN),
            3 => depth.format = Format::Rgba8Unorm,
            4 => depth.stencil.front.pass = StencilOp::Replace,
            5 => depth.stencil.write_mask = 1,
            6 => p.samples = SampleCount::Two,
            7 => p.targets[0].write_mask = 16,
            _ => (),
        }
        p.depth = Some(depth);
        add(
            "pipeline",
            vec![
                shader(),
                CreatePipelineLayout(h(0), vec![]),
                CreateRenderPipeline(h(0), p),
            ],
        );
    }
    for i in 0..11 {
        let mut a = tex(8);
        let mut d = tex(8);
        let mut p = PassDesc {
            colors: vec![color(0)],
            ..pass()
        };
        let mut view = CreateTextureView(h(1), h(1));
        match i {
            0 => p.colors.push(color(0)),
            1 => {
                p.colors.push(color(1));
                d.size.width = 3;
            }
            2 => {
                p.colors[0].resolve = Some(h(1));
                view = CreateTextureViewMip {
                    handle: h(1),
                    texture: h(1),
                    base_mip: 0,
                    mip_count: 2,
                };
            }
            3 => p.colors[0].resolve = Some(h(1)),
            4 => {
                a.samples = SampleCount::Four;
                p.colors[0].resolve = Some(h(1));
                let mut c = color(2);
                c.resolve = Some(h(1));
                p.colors.push(c);
            }
            5 => p.reads.push(h(1)),
            6 => p.colors[0].load = ColorLoad::Clear([Scalar::new(f32::INFINITY); 4]),
            7 => {
                d.format = Format::Depth32Float;
                p.depth = Some(DepthAttachment {
                    view: h(1),
                    load: DepthLoad::Clear(Scalar::new(-1.)),
                    store: Store::Store,
                });
            }
            8 => a.samples = SampleCount::Two,
            9 => {
                a.samples = SampleCount::Four;
                p.colors[0].resolve = Some(h(1));
            }
            _ => {
                d.size.height = 3;
                p.colors.push(color(1));
            }
        }
        add(
            if i == 3 { "native/resolve" } else { "pass" },
            vec![
                CreateTexture(h(0), a.clone()),
                CreateTextureView(h(0), h(0)),
                CreateMipTexture(h(1), d, if i == 2 { 2 } else { 1 }),
                view,
                CreateTexture(h(2), a),
                CreateTextureView(h(2), h(2)),
                BeginRenderPass(p),
                EndRenderPass,
            ],
        );
    }
    use BindingKind as K;
    for (kind, usage, fmt) in [
        (K::Texture, 8, Format::Rgba8Unorm),
        (K::Texture, 4, Format::Rgba8Unorm),
        (K::TextureUint, 4, Format::Rgba8Unorm),
        (K::TextureUint, 8, Format::R32Uint),
        (K::TextureUnfilterable, 4, Format::R32Uint),
        (K::StorageTextureWriteRgba8Unorm, 4, Format::Rgba8Unorm),
        (K::StorageTextureWriteRgba8Unorm, 32, Format::Rgba8Unorm),
        (K::Uniform, 4, Format::Rgba8Unorm),
    ] {
        let mut d = tex(usage);
        d.format = fmt;
        add(
            "texture-binding",
            vec![
                CreateTexture(h(0), d),
                CreateTextureView(h(0), h(0)),
                CreateBindGroupLayout(h(0), vec![layout(0, kind)]),
                CreateBindGroup(h(0), h(0), vec![b(0, BindingResource::Texture(h(0)))]),
                cp(),
                SetComputeBindGroup(0, h(0)),
                EndComputePass,
            ],
        );
    }
    for i in 0..7 {
        let mut layout_entries = vec![layout(0, K::StorageReadWrite)];
        let mut bindings = vec![b(
            0,
            BindingResource::Buffer(h(0), 0, if i == 0 { 3 } else { 4 }),
        )];
        if i == 1 {
            bindings.clear();
        }
        if i == 2 || i == 3 {
            layout_entries.push(layout(1, K::StorageReadWrite));
            bindings.push(b(
                if i == 2 { 0 } else { 1 },
                BindingResource::Buffer(h(0), 0, 4),
            ));
        }
        let mut v = vec![
            buffer(32),
            CreateBindGroupLayout(h(0), layout_entries),
            CreateBindGroup(h(0), h(0), bindings),
            CreateBindGroupLayout(h(1), vec![]),
        ];
        v.extend(compute(vec![h(if i == 4 { 1 } else { 0 })]));
        if i != 5 {
            v.push(SetComputeBindGroup(0, h(0)));
        }
        v.extend([DispatchWorkgroups(1, 1, 1), EndComputePass]);
        add("storage-group", v);
    }
    for (usage, r, w) in [(8, 1, 0), (8, 0, 1), (32, 0, 2), (36, 1, 1)] {
        add(
            "compute-pass",
            vec![
                CreateTexture(h(0), tex(usage)),
                CreateTextureView(h(0), h(0)),
                BeginComputePass(ComputePassDesc {
                    reads: vec![h(0); r],
                    writes: vec![h(0); w],
                    pass: 0,
                }),
                EndComputePass,
            ],
        );
    }
    for n in [0, 1, 65535, 65536, u32::MAX] {
        for xyz in [(n, 1, 1), (1, n, 1), (1, 1, n)] {
            let mut v = compute(vec![]);
            v.extend([DispatchWorkgroups(xyz.0, xyz.1, xyz.2), EndComputePass]);
            add("dispatch-count", v);
        }
    }

    let mut pipe = pipeline();
    pipe.fragment_entry = Some(ByteRange {
        offset: 64,
        length: 1,
    });
    add(
        "fragment-range",
        vec![
            shader(),
            CreatePipelineLayout(h(0), vec![]),
            CreateRenderPipeline(h(0), pipe),
        ],
    );
    for (width, height) in [(0, 1), (1, 0), (4, 4), (5, 4), (4, 5)] {
        let region = Rect {
            x: 0,
            y: 0,
            width,
            height,
        };
        add(
            "texture-rectangle",
            vec![
                CreateTexture(h(0), tex(2)),
                WriteTexture(
                    h(0),
                    region,
                    ByteRange {
                        offset: 0,
                        length: 64,
                    },
                    16,
                    0,
                ),
            ],
        );
    }
    for i in 0..5 {
        let mut a = tex(1);
        let mut b = tex(2);
        a.format = Format::Depth32Float;
        b.format = Format::Depth32Float;
        match i {
            0 => a.size.width += 1,
            1 => a.size.height += 1,
            2 => b.size.width += 1,
            3 => b.size.height += 1,
            _ => (),
        }
        add(
            "depth-copy",
            vec![
                CreateTexture(h(0), a),
                CreateTexture(h(1), b),
                CopyTexture {
                    source: h(0),
                    region: Rect {
                        x: 0,
                        y: 0,
                        width: 4,
                        height: 4,
                    },
                    target: h(1),
                    x: 0,
                    y: 0,
                },
            ],
        );
    }
    for i in 0..10 {
        let mut image = CompletedImage {
            texture: h(0),
            adapter: AdapterIdentity {
                backend: 1,
                vendor: 2,
                device: 3,
            },
            format: Format::Rgba8Unorm,
            size: tex(4).size,
            generation: 1,
            producer_completion: 1 << 32,
            consumer_release: 1 << 32,
        };
        match i {
            0 => image.adapter.backend = 0,
            1 => image.adapter.vendor = 0,
            2 => image.adapter.device = 0,
            3 => image.size.width = 3,
            4 => image.generation = 0,
            5 => image.producer_completion = 0,
            6 => image.consumer_release -= 1,
            7 => image.format = Format::R8Unorm,
            _ => (),
        }
        add(
            if i == 8 { "no-adapter" } else { "image" },
            vec![
                CreateTexture(h(0), tex(4)),
                Present {
                    target: PresentTarget::CompletedImage(image),
                },
            ],
        );
    }

    let mut store = tex(32);
    store.format = Format::Rgba16Float;
    let storage = BindingKind::StorageTextureWriteRgba16Float;
    for write in [false, true] {
        let views = if write { vec![h(0)] } else { vec![] };
        add(
            "storage-16",
            vec![
                CreateTexture(h(0), store.clone()),
                CreateTextureView(h(0), h(0)),
                CreateBindGroupLayout(h(0), vec![layout(0, storage)]),
                CreateBindGroup(h(0), h(0), vec![b(0, BindingResource::Texture(h(0)))]),
                BeginComputePass(ComputePassDesc {
                    reads: vec![],
                    writes: views,
                    pass: 0,
                }),
                SetComputeBindGroup(0, h(0)),
                EndComputePass,
            ],
        );
    }
    for name in ["native/baked", "portable/baked"] {
        add(
            name,
            vec![CreateBakedShaderModule(
                h(0),
                ShaderKey([255; 32]),
                Capabilities(0),
            )],
        );
    }

    // Isolate each resolve predicate. A single-level mip view may resolve
    // into a texture with more levels than the source.
    for i in 0..9 {
        let mut src = tex(8);
        src.samples = SampleCount::Four;
        let mut dst = tex(8);
        let mut base_mip = 0;
        match i {
            0 => src.samples = SampleCount::One,
            1 => dst.samples = SampleCount::Four,
            2 => dst.size.width += 1,
            3 => dst.size.height += 1,
            4 => dst.format = Format::Bgra8Unorm,
            5 => dst.usage = TextureUsage(4),
            6 => {
                dst.size.width *= 2;
                dst.size.height *= 2;
                base_mip = 1;
            }
            _ => (),
        }
        let mut attachment = color(0);
        attachment.resolve = Some(h(1));
        add(
            "resolve-component",
            vec![
                CreateTexture(h(0), src),
                CreateTextureView(h(0), h(0)),
                CreateMipTexture(h(1), dst, if i == 6 || i == 7 { 2 } else { 1 }),
                if i == 7 {
                    CreateTextureView(h(1), h(1))
                } else {
                    CreateTextureViewMip {
                        handle: h(1),
                        texture: h(1),
                        base_mip,
                        mip_count: 1,
                    }
                },
                BeginRenderPass(PassDesc {
                    colors: vec![attachment],
                    ..pass()
                }),
                EndRenderPass,
            ],
        );
    }

    // A valid first binding must not skip the remaining group entries.
    for destroyed in [None, Some(0), Some(1)] {
        let mut cmds = vec![
            shader(),
            CreateTexture(h(0), tex(8)),
            CreateTextureView(h(0), h(0)),
            buffer(16),
            CreateBuffer(
                h(1),
                BufferDesc {
                    size: 64,
                    usage: BufferUsage(16),
                },
            ),
            CreateBindGroupLayout(h(0), vec![layout(0, K::Uniform), layout(1, K::Uniform)]),
            CreateBindGroup(
                h(0),
                h(0),
                vec![
                    b(0, BindingResource::Buffer(h(0), 0, 4)),
                    b(1, BindingResource::Buffer(h(1), 0, 4)),
                ],
            ),
            CreatePipelineLayout(h(0), vec![h(0)]),
            CreateRenderPipeline(h(0), pipeline()),
        ];
        if let Some(key) = destroyed {
            cmds.push(Destroy(Kind::Buffer, h(key)));
        }
        let unit = || Span { start: 0, end: 1 };
        cmds.extend([
            BeginRenderPass(PassDesc {
                colors: vec![color(0)],
                ..pass()
            }),
            SetPipeline(h(0)),
            SetBindGroup(0, h(0)),
            Draw(unit(), unit()),
            EndRenderPass,
        ]);
        add("draw-two-buffers", cmds);
    }

    // Live texture view whose texture was destroyed before bind or compute pass.
    add(
        "destroyed-texture-bind-view",
        vec![
            CreateTexture(h(0), tex(4)),
            CreateTextureView(h(0), h(0)),
            Destroy(Kind::Texture, h(0)),
            CreateBindGroupLayout(h(0), vec![layout(0, K::Texture)]),
            CreateBindGroup(h(0), h(0), vec![b(0, BindingResource::Texture(h(0)))]),
        ],
    );
    for side in 0..2 {
        let mut usage = 4;
        let (reads, writes) = if side == 0 {
            (vec![h(0)], vec![])
        } else {
            usage = 32;
            (vec![], vec![h(0)])
        };
        add(
            "destroyed-texture-compute-view",
            vec![
                CreateTexture(h(0), tex(usage)),
                CreateTextureView(h(0), h(0)),
                Destroy(Kind::Texture, h(0)),
                BeginComputePass(ComputePassDesc {
                    reads,
                    writes,
                    pass: 0,
                }),
                EndComputePass,
            ],
        );
    }

    // Invalid UTF-8 continuation bytes (below lo, above hi, overlong, surrogate).
    for bad in [
        &[0xc2u8, 0x20][..],
        &[0xe0u8, 0x80, 0x80][..],
        &[0xedu8, 0xa0, 0x80][..],
        &[0xf0u8, 0x80, 0x80, 0x80][..],
    ] {
        let f = Frame {
            commands: vec![CreateShaderModule(
                h(0),
                ByteRange {
                    offset: 0,
                    length: bad.len() as u32,
                },
                Capabilities(0),
            )],
            bytes: bad.to_vec(),
        };
        let mut v = [1u32, 0, 0, 0, 0, 0, 1, 7, 0]
            .map(u32::to_le_bytes)
            .concat();
        let data = encode(&f);
        super::push(&mut v, data.len() as u32);
        v.extend(data);
        emit(3, "shader-bad-utf8-cont", v);
    }
    let mut add = |name: &str, cmds: Vec<Command>| {
        let (kind, v) = packet(name, cmds);
        emit(kind, name, v);
    };

    // Each zero texture dimension on its own, with valid usage.
    for (width, height) in [(0, 4), (4, 0), (0, 0)] {
        let mut d = tex(8);
        d.size = Size { width, height };
        add("texture-extent", vec![CreateTexture(h(0), d)]);
    }
    // Each stencil field away from its default on its own, on each face.
    for i in 0..10 {
        let mut p = pipeline();
        let mut depth = DepthState {
            format: Format::Depth32Float,
            write: true,
            compare: Compare::Always,
            stencil: Default::default(),
            bias_constant: 0,
            bias_slope: Scalar(0),
        };
        let s = &mut depth.stencil;
        match i {
            0 => s.front.compare = Compare::Never,
            1 => s.front.fail = StencilOp::Zero,
            2 => s.front.depth_fail = StencilOp::Invert,
            3 => s.back.compare = Compare::Less,
            4 => s.back.fail = StencilOp::Replace,
            5 => s.back.depth_fail = StencilOp::Zero,
            6 => s.back.pass = StencilOp::DecrementWrap,
            7 => s.read_mask = 1,
            8 => s.write_mask = u32::MAX,
            _ => (),
        }
        p.depth = Some(depth);
        add(
            "stencil-field",
            vec![
                shader(),
                CreatePipelineLayout(h(0), vec![]),
                CreateRenderPipeline(h(0), p),
            ],
        );
    }
    // A render pass that reads a texture the table cannot return.
    for i in 0..4 {
        let read = if i == 1 {
            Handle::new(0, 0)
        } else {
            h(if i == 0 { 3 } else { 1 })
        };
        let mut cmds = vec![
            CreateTexture(h(0), tex(8)),
            CreateTextureView(h(0), h(0)),
            CreateTexture(h(1), tex(4)),
        ];
        if i == 2 {
            cmds.push(Destroy(Kind::Texture, h(1)));
        }
        cmds.extend([
            BeginRenderPass(PassDesc {
                colors: vec![color(0)],
                reads: vec![read],
                ..pass()
            }),
            EndRenderPass,
        ]);
        add("pass-read-missing", cmds);
    }
    // A live frame whose footer or body no longer matches its checksum.
    let live = Frame {
        commands: vec![CreateTexture(h(0), tex(8)), Destroy(Kind::Texture, h(0))],
        bytes: vec![1, 2, 3],
    };
    let mut good = vec![];
    live.encode_live(&mut good);
    for flip in [
        None,
        Some(good.len() - 1),
        Some(good.len() - 4),
        Some(good.len() - 5),
    ] {
        let mut b = good.clone();
        if let Some(i) = flip {
            b[i] ^= 1;
        }
        emit(1, "live-checksum", b);
    }
    let mut add = |name: &str, cmds: Vec<Command>| {
        let (kind, v) = packet(name, cmds);
        emit(kind, name, v);
    };
    // Storage texture bindings: a format other than the binding's, or a
    // view of more than one mip level, each on its own.
    for (kind, fmt, levels, whole) in [
        (K::StorageTextureWriteRgba8Unorm, Format::R32Float, 1, true),
        (K::StorageTextureWriteR32Float, Format::Rgba8Unorm, 1, true),
        (K::StorageTextureWriteRgba16Float, Format::R32Uint, 1, true),
        (K::StorageTextureWriteR32Float, Format::R32Float, 1, true),
        (
            K::StorageTextureWriteRgba8Unorm,
            Format::Rgba8Unorm,
            2,
            true,
        ),
        (
            K::StorageTextureWriteRgba8Unorm,
            Format::Rgba8Unorm,
            2,
            false,
        ),
    ] {
        let mut d = tex(32);
        d.format = fmt;
        add(
            "storage-texture-binding",
            vec![
                CreateMipTexture(h(0), d, levels),
                if whole {
                    CreateTextureView(h(0), h(0))
                } else {
                    CreateTextureViewMip {
                        handle: h(0),
                        texture: h(0),
                        base_mip: 0,
                        mip_count: 1,
                    }
                },
                CreateBindGroupLayout(h(0), vec![layout(0, kind)]),
                CreateBindGroup(h(0), h(0), vec![b(0, BindingResource::Texture(h(0)))]),
            ],
        );
    }
    // A bind group whose layout is unknown, stale or destroyed.
    for i in 0..4 {
        let mut cmds = vec![CreateBindGroupLayout(h(0), vec![layout(0, K::Uniform)])];
        if i == 2 {
            cmds.push(Destroy(Kind::BindGroupLayout, h(0)));
        }
        let group_layout = match i {
            0 => h(5),
            1 => Handle::new(0, 0),
            _ => h(0),
        };
        cmds.push(CreateBindGroup(h(0), group_layout, vec![]));
        add("group-layout-missing", cmds);
    }
    // A mip level whose width or height rounds below one texel counts as one.
    for (width, height) in [(1, 4), (4, 1), (2, 4)] {
        let mut d = tex(8);
        d.size = Size { width, height };
        add(
            "mip-attachment-size",
            vec![
                CreateMipTexture(h(0), d, 3),
                CreateTextureViewMip {
                    handle: h(0),
                    texture: h(0),
                    base_mip: 2,
                    mip_count: 1,
                },
                CreateTexture(
                    h(1),
                    TextureDesc {
                        size: Size {
                            width: 1,
                            height: 1,
                        },
                        ..tex(8)
                    },
                ),
                CreateTextureView(h(1), h(1)),
                BeginRenderPass(PassDesc {
                    colors: vec![color(0), color(1)],
                    ..pass()
                }),
                EndRenderPass,
            ],
        );
    }
    // A layout and a group with 64 entries, so their maps are much larger
    // than one map entry.
    let entries: Vec<u32> = (100..164).collect();
    add(
        "wide-group",
        vec![
            buffer(16),
            CreateBindGroupLayout(
                h(0),
                entries.iter().map(|&i| layout(i, K::Uniform)).collect(),
            ),
            CreateBindGroup(
                h(0),
                h(0),
                entries
                    .iter()
                    .map(|&i| b(i, BindingResource::Buffer(h(0), 0, 4)))
                    .collect(),
            ),
        ],
    );
    // A native byte range whose end passes u32::MAX lies outside the arena.
    for (offset, length) in [(u32::MAX, 1), (u32::MAX - 15, 32), (u32::MAX - 1, 1)] {
        add(
            "range-wrap",
            vec![CreateShaderModule(
                h(0),
                ByteRange { offset, length },
                Capabilities(0),
            )],
        );
    }
    // Presenting a texture the table cannot return.
    for (i, target) in [
        PresentTarget::SharedTexture(h(5)),
        PresentTarget::Surface {
            texture: h(5),
            surface: SurfaceId(7),
        },
        PresentTarget::SharedTexture(Handle::new(0, 0)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut cmds = vec![CreateTexture(h(0), tex(2))];
        if i == 2 {
            cmds.clear();
        }
        cmds.push(Present { target });
        add("present-missing", cmds);
    }
    // Pipelines whose layout or shader is unknown.
    for i in 0..4 {
        let mut cmds = vec![shader(), CreatePipelineLayout(h(0), vec![])];
        let (layout, module) = match i {
            0 | 2 => (h(3), h(0)),
            _ => (h(0), h(3)),
        };
        if i < 2 {
            let mut p = pipeline();
            p.layout = layout;
            p.shader = module;
            cmds.push(CreateRenderPipeline(h(0), p));
        } else {
            cmds.push(CreateComputePipeline(
                h(0),
                ComputePipelineDesc {
                    layout,
                    shader: module,
                    entry: TEXT,
                },
            ));
        }
        add("pipeline-missing", cmds);
    }
    // No fragment stage: with no targets a depth state is required.
    for depth in [false, true] {
        let mut p = pipeline();
        p.fragment_entry = None;
        p.targets.clear();
        if depth {
            p.depth = Some(DepthState {
                format: Format::Depth32Float,
                write: true,
                compare: Compare::Always,
                stencil: Default::default(),
                bias_constant: 0,
                bias_slope: Scalar(0),
            });
        }
        add(
            "depth-only",
            vec![
                shader(),
                CreatePipelineLayout(h(0), vec![]),
                CreateRenderPipeline(h(0), p),
            ],
        );
    }
    // A sampler slot given a buffer or a texture, with a sampler that has
    // the same handle.
    for kind in [K::Sampler, K::ComparisonSampler] {
        for resource in [
            BindingResource::Buffer(h(0), 0, 4),
            BindingResource::Texture(h(0)),
            BindingResource::Sampler(h(0)),
        ] {
            add(
                "sampler-slot",
                vec![
                    buffer(16),
                    CreateTexture(h(0), tex(4)),
                    CreateTextureView(h(0), h(0)),
                    CreateSampler(
                        h(0),
                        SamplerDesc {
                            address: AddressMode::Repeat,
                            mag: Filter::Linear,
                            min: Filter::Linear,
                            mipmap: Filter::Linear,
                            compare: None,
                        },
                    ),
                    CreateBindGroupLayout(h(0), vec![layout(0, kind)]),
                    CreateBindGroup(h(0), h(0), vec![b(0, resource)]),
                ],
            );
        }
    }
    // Valid UTF-8 shader text with every lead-byte class, one per frame.
    for text in [
        "a\u{80}\u{7ff}",
        "\u{800}\u{fff}",
        "\u{1000}\u{d7ff}",
        "\u{e000}\u{ffff}",
        "\u{10000}\u{3ffff}",
        "\u{40000}\u{fffff}",
        "\u{100000}\u{10ffff}",
    ] {
        let f = Frame {
            commands: vec![CreateShaderModule(
                h(0),
                ByteRange {
                    offset: 0,
                    length: text.len() as u32,
                },
                Capabilities(0),
            )],
            bytes: text.as_bytes().to_vec(),
        };
        let mut v = [1u32, 0, 0, 0, 0, 0, 1, 7, 0]
            .map(u32::to_le_bytes)
            .concat();
        let data = encode(&f);
        super::push(&mut v, data.len() as u32);
        v.extend(data);
        add_raw(&mut emit, "shader-utf8-valid", v);
    }
    // Buffer bindings that end exactly at, or just past, the buffer's end.
    for (offset, size) in [(60, 4), (64, 0), (0, 64), (61, 4), (65, 0), (0, 65)] {
        add2(
            &mut emit,
            "buffer-binding-end",
            vec![
                buffer(16),
                CreateBindGroupLayout(h(0), vec![layout(0, K::Uniform)]),
                CreateBindGroup(
                    h(0),
                    h(0),
                    vec![b(0, BindingResource::Buffer(h(0), offset, size))],
                ),
            ],
        );
    }
    // Depth attachments the pass cannot use, after valid colors.
    for i in 0..4 {
        let mut d = tex(8);
        match i {
            0 => (),
            1 => d.format = Format::Depth32Float,
            2 => {
                d.format = Format::Depth32Float;
                d.size.width = 8;
            }
            _ => d.format = Format::Depth32Float,
        }
        let depth_view = if i == 0 { h(5) } else { h(1) };
        add2(
            &mut emit,
            "depth-attachment",
            vec![
                CreateTexture(h(0), tex(8)),
                CreateTextureView(h(0), h(0)),
                CreateTexture(h(1), d),
                CreateTextureView(h(1), h(1)),
                BeginRenderPass(PassDesc {
                    colors: vec![color(0)],
                    depth: Some(DepthAttachment {
                        view: depth_view,
                        load: DepthLoad::Clear(Scalar::new(if i == 3 { 1.0 } else { 0.5 })),
                        store: Store::Store,
                    }),
                    ..pass()
                }),
                EndRenderPass,
            ],
        );
    }
    // A draw group whose sampler entry precedes a destroyed buffer.
    for destroy in [false, true] {
        let mut cmds = vec![
            shader(),
            CreateTexture(h(0), tex(8)),
            CreateTextureView(h(0), h(0)),
            buffer(16),
            CreateSampler(
                h(0),
                SamplerDesc {
                    address: AddressMode::Repeat,
                    mag: Filter::Linear,
                    min: Filter::Linear,
                    mipmap: Filter::Linear,
                    compare: None,
                },
            ),
            CreateBindGroupLayout(h(0), vec![layout(0, K::Sampler), layout(1, K::Uniform)]),
            CreateBindGroup(
                h(0),
                h(0),
                vec![
                    b(0, BindingResource::Sampler(h(0))),
                    b(1, BindingResource::Buffer(h(0), 0, 4)),
                ],
            ),
            CreatePipelineLayout(h(0), vec![h(0)]),
            CreateRenderPipeline(h(0), pipeline()),
        ];
        if destroy {
            cmds.push(Destroy(Kind::Buffer, h(0)));
        }
        let unit = || Span { start: 0, end: 1 };
        cmds.extend([
            BeginRenderPass(PassDesc {
                colors: vec![color(0)],
                ..pass()
            }),
            SetPipeline(h(0)),
            SetBindGroup(0, h(0)),
            Draw(unit(), unit()),
            EndRenderPass,
        ]);
        add2(&mut emit, "draw-sampler-then-buffer", cmds);
    }
    // 32-bit indices need 4-byte offsets and sizes; 16-bit ones need 2.
    for (format, offset, size) in [
        (IndexFormat::Uint32, 2, 4),
        (IndexFormat::Uint32, 4, 6),
        (IndexFormat::Uint32, 4, 4),
        (IndexFormat::Uint16, 2, 6),
    ] {
        add2(
            &mut emit,
            "index-alignment",
            vec![
                buffer(4),
                BeginRenderPass(pass()),
                SetIndexBuffer(h(0), format, offset, size),
                EndRenderPass,
            ],
        );
    }
    // Reading back a texture the table cannot return.
    for texture in [h(5), Handle::new(0, 0), h(0)] {
        add2(
            &mut emit,
            "read-texture-missing",
            vec![
                CreateTexture(h(0), tex(1)),
                ReadTexture { texture, into: 0 },
            ],
        );
    }
    // Storage bindings are visible to compute only.
    for kind in [
        K::StorageReadWrite,
        K::StorageTextureWriteRgba16Float,
        K::StorageTextureWriteR32Float,
        K::StorageTextureWriteRgba8Unorm,
    ] {
        for visibility in [Stages::Fragment, Stages::Compute] {
            add2(
                &mut emit,
                "storage-visibility",
                vec![CreateBindGroupLayout(
                    h(0),
                    vec![BindingLayout {
                        binding: 0,
                        kind,
                        visibility,
                    }],
                )],
            );
        }
    }
    // Copying from or to a texture the table cannot return.
    for (source, target) in [(h(5), h(1)), (h(0), h(5)), (h(0), h(1))] {
        let mut a = tex(1);
        let mut b = tex(2);
        a.format = Format::Depth32Float;
        b.format = Format::Depth32Float;
        add2(
            &mut emit,
            "copy-missing",
            vec![
                CreateTexture(h(0), a),
                CreateTexture(h(1), b),
                CopyTexture {
                    source,
                    region: Rect {
                        x: 0,
                        y: 0,
                        width: 4,
                        height: 4,
                    },
                    target,
                    x: 0,
                    y: 0,
                },
            ],
        );
    }
    // Presentable formats stop below Rg16Float.
    for format in [
        Format::Rgba16Float,
        Format::Rg16Float,
        Format::R8Unorm,
        Format::Depth32Float,
    ] {
        let mut d = tex(2);
        d.format = format;
        add2(
            &mut emit,
            "present-format",
            vec![
                CreateTexture(h(0), d),
                Present {
                    target: PresentTarget::SharedTexture(h(0)),
                },
            ],
        );
    }
    // A compute bind group that is unknown, or whose texture was destroyed.
    for i in 0..3 {
        let mut cmds = vec![
            CreateTexture(h(0), tex(4)),
            CreateTextureView(h(0), h(0)),
            CreateBindGroupLayout(h(0), vec![layout(0, K::Texture)]),
            CreateBindGroup(h(0), h(0), vec![b(0, BindingResource::Texture(h(0)))]),
        ];
        if i == 1 {
            cmds.push(Destroy(Kind::Texture, h(0)));
        }
        cmds.extend(compute(vec![h(0)]));
        cmds.extend([
            SetComputeBindGroup(0, if i == 0 { h(5) } else { h(0) }),
            DispatchWorkgroups(1, 1, 1),
            EndComputePass,
        ]);
        add2(&mut emit, "compute-group-missing", cmds);
    }
    // A dispatch whose pipeline layout was destroyed after the pipeline.
    for destroy in [false, true] {
        let mut cmds = vec![
            shader(),
            CreatePipelineLayout(h(0), vec![]),
            CreateComputePipeline(
                h(0),
                ComputePipelineDesc {
                    layout: h(0),
                    shader: h(0),
                    entry: TEXT,
                },
            ),
        ];
        if destroy {
            cmds.push(Destroy(Kind::PipelineLayout, h(0)));
        }
        cmds.extend([
            cp(),
            SetComputePipeline(h(0)),
            DispatchWorkgroups(1, 1, 1),
            EndComputePass,
        ]);
        add2(&mut emit, "compute-layout-destroyed", cmds);
    }
    // Empty and reversed draw spans.
    for (vertices, instances) in [
        ((1, 1), (0, 1)),
        ((0, 1), (2, 2)),
        ((2, 1), (0, 1)),
        ((0, 1), (3, 2)),
    ] {
        add2(
            &mut emit,
            "draw-span",
            vec![
                shader(),
                CreatePipelineLayout(h(0), vec![]),
                CreateRenderPipeline(h(0), pipeline()),
                CreateTexture(h(0), tex(8)),
                CreateTextureView(h(0), h(0)),
                BeginRenderPass(PassDesc {
                    colors: vec![color(0)],
                    ..pass()
                }),
                SetPipeline(h(0)),
                Draw(
                    Span {
                        start: vertices.0,
                        end: vertices.1,
                    },
                    Span {
                        start: instances.0,
                        end: instances.1,
                    },
                ),
                EndRenderPass,
            ],
        );
    }
    // Lifecycle attach and resize with one invalid field at a time.
    let one = Scalar::new(1.0).0;
    for event in [0u32, 1] {
        for (width, height, scale) in [
            (0, 1, one),
            (1, 0, one),
            (1, 1, 0),
            (1, 1, 0x7f800000),
            (1, 1, 0x7f7fffff),
            (1, 1, 1),
        ] {
            // A detached K state carries no size, matching Lifecycle::new.
            let bits = event;
            emit(
                4,
                "life-field",
                [
                    bits,
                    4 * bits,
                    8 * bits,
                    one * bits,
                    1,
                    event,
                    width,
                    height,
                    scale,
                ]
                .map(u32::to_le_bytes)
                .concat(),
            );
        }
    }
    // Texture writes that name a missing or destroyed texture.
    for (mip, destroy) in [(false, false), (false, true), (true, false), (true, true)] {
        let target = if destroy { h(0) } else { h(5) };
        let rect = Rect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        let mut cmds = vec![CreateTexture(h(0), tex(2))];
        if destroy {
            cmds.push(Destroy(Kind::Texture, h(0)));
        }
        cmds.push(if mip {
            WriteTextureMip(target, rect, TEXT, 4, 0, 0)
        } else {
            WriteTexture(target, rect, TEXT, 4, 0)
        });
        add2(&mut emit, "write-texture-missing", cmds);
    }
    // Pipeline entry names that are not UTF-8, with valid shader text.
    let bad = ByteRange {
        offset: 1,
        length: 1,
    };
    for which in 0..3 {
        let mut p = pipeline();
        let create = match which {
            0 => {
                p.vertex_entry = bad;
                CreateRenderPipeline(h(0), p)
            }
            1 => {
                p.fragment_entry = Some(bad);
                CreateRenderPipeline(h(0), p)
            }
            _ => CreateComputePipeline(
                h(0),
                ComputePipelineDesc {
                    layout: h(0),
                    shader: h(0),
                    entry: bad,
                },
            ),
        };
        let f = Frame {
            commands: vec![shader(), CreatePipelineLayout(h(0), vec![]), create],
            bytes: vec![b'a', 0xff],
        };
        let mut v = [1u32, 0, 0, 0, 0, 0, 1, 7, 0]
            .map(u32::to_le_bytes)
            .concat();
        let data = encode(&f);
        super::push(&mut v, data.len() as u32);
        v.extend(data);
        add_raw(&mut emit, "pipeline-entry-utf8", v);
    }
    // A loaded color attachment followed by a cleared one whose view index
    // has the bit pattern of a non-finite float.
    for index in [0x7f800000u32, 0x7fc00000, 0xffffffff] {
        add2(
            &mut emit,
            "load-then-clear",
            vec![
                CreateTexture(h(0), tex(8)),
                CreateTextureView(h(0), h(0)),
                CreateTexture(h(1), tex(8)),
                CreateTextureView(h(index), h(1)),
                BeginRenderPass(PassDesc {
                    colors: vec![
                        color(0),
                        ColorAttachment {
                            view: h(index),
                            resolve: None,
                            load: ColorLoad::Clear([Scalar(0); 4]),
                            store: Store::Store,
                        },
                    ],
                    ..pass()
                }),
                EndRenderPass,
            ],
        );
    }
}
fn add_raw(emit: &mut impl FnMut(u8, &str, Vec<u8>), name: &str, v: Vec<u8>) {
    emit(3, name, v);
}
fn add2(emit: &mut impl FnMut(u8, &str, Vec<u8>), name: &str, cmds: Vec<Command>) {
    let (kind, v) = packet(name, cmds);
    emit(kind, name, v);
}
