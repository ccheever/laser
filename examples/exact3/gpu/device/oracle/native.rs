use exact_gpu_device::*;
fn main() {
    let t = ResourceTable::new(1, Capabilities(0));
    let tex = Handle::new(6, 1);
    let view = Handle::new(7, 1);
    let desc = TextureDesc {
        size: Size {
            width: 7,
            height: 5,
        },
        format: Format::Bgra8Unorm,
        usage: TextureUsage::RENDER_ATTACHMENT,
        samples: SampleCount::One,
        layers: 0,
    };
    let frame = Frame {
        commands: vec![
            Command::CreateTexture(tex, desc.clone()),
            Command::CreateTextureView(view, tex),
            Command::CreateBuffer(
                Handle::new(42, 1),
                BufferDesc {
                    size: 16,
                    usage: BufferUsage::COPY_DST,
                },
            ),
        ],
        bytes: vec![],
    };
    for fail in [false, true] {
        println!("== trace preflight fail={fail}");
        let mut count = 0;
        let mut check = |_: &Command, v: ValidationView<'_, '_>| {
            count += 1;
            let a = v.texture(&tex)?;
            assert_eq!(a, &desc);
            if count == 2 {
                assert_eq!(v.attachment(&view)?, a);
                assert_eq!(v.attachment_size(&view)?, desc.size);
                assert_eq!(v.view_mip(&view)?, (tex, 0, 1));
                if fail {
                    return Err("unknown Buffer handle 42; λ".to_string());
                }
            }
            Ok(())
        };
        let r = validate_native(&frame, &t, &mut check);
        println!("{r:?} {count}");
        if fail {
            assert_eq!(count, 2);
            let e = r.unwrap_err();
            assert_eq!(e.command_index, 1);
            assert_eq!(e.reason, "use before creation: unknown Buffer handle 42; λ");
        } else {
            assert_eq!(count, 3);
            count = 0;
            assert_eq!(
                r,
                validate_native_whole(&frame, &t, |_, v| {
                    count += 1;
                    v.texture(&tex)?;
                    if count == 2 {
                        v.attachment(&view)?;
                        v.attachment_size(&view)?;
                        v.view_mip(&view)?;
                    }
                    Ok(())
                })
            );
        }
    }

    // Render bind groups outlive their pass and a following compute pass
    // (Rust clears them only at the next BeginRenderPass); compute groups
    // live only inside their pass. The callback runs after each command.
    fn h<T>(n: u32) -> Handle<T> {
        Handle::new(n, 1)
    }
    let layout = |n: u32, visibility: Stages| {
        Command::CreateBindGroupLayout(
            h(n),
            vec![BindingLayout {
                binding: 0,
                kind: BindingKind::Uniform,
                visibility,
            }],
        )
    };
    let group = |n: u32, size: u64| {
        Command::CreateBindGroup(
            h(n),
            h(n),
            vec![Binding {
                binding: 0,
                resource: BindingResource::Buffer(h(0), 0, size),
            }],
        )
    };
    let frame = Frame {
        commands: vec![
            Command::CreateBuffer(
                h(0),
                BufferDesc {
                    size: 64,
                    usage: BufferUsage::UNIFORM,
                },
            ),
            layout(1, Stages::Fragment),
            layout(2, Stages::Compute),
            group(1, 16),
            group(2, 32),
            Command::BeginRenderPass(PassDesc {
                colors: vec![],
                depth: None,
                reads: vec![],
                pass: 0,
            }),
            Command::SetBindGroup(0, h(1)),
            Command::EndRenderPass,
            Command::BeginComputePass(ComputePassDesc {
                reads: vec![],
                writes: vec![],
                pass: 0,
            }),
            Command::SetComputeBindGroup(0, h(2)),
            Command::EndComputePass,
            Command::CreateBuffer(
                h(3),
                BufferDesc {
                    size: 4,
                    usage: BufferUsage::COPY_DST,
                },
            ),
        ],
        bytes: vec![],
    };
    println!("== trace render groups after their pass");
    let mut seen = vec![];
    let r = validate_native(&frame, &t, |c, v| {
        let render = matches!(
            c,
            Command::EndRenderPass
                | Command::BeginComputePass(_)
                | Command::SetComputeBindGroup(..)
                | Command::EndComputePass
                | Command::CreateBuffer(..)
        ) && seen.len() > 5;
        if render {
            seen.push(format!("{c:?} group {:?}", v.group(0)?));
        } else {
            seen.push(format!("{c:?}"));
        }
        if matches!(c, Command::SetComputeBindGroup(..)) {
            seen.push(format!("compute group {:?}", v.compute_group(0)?));
        }
        Ok(())
    });
    println!("{r:?}");
    for s in seen {
        println!("{s}");
    }

    // Every adapter entry must reach an observed result (rule R9; see
    // oracle/adapter/bypass.py). These print the answers of public helpers
    // over their whole domain and a recorder session with a hidden surface.
    println!("== trace public helpers");
    use Format::*;
    for f in [
        Rgba8Unorm, Rgba8UnormSrgb, Bgra8Unorm, Bgra8UnormSrgb, Depth32Float, R8Unorm, Rgba16Float,
        Rg16Float, R32Uint, R32Float, Astc4x4Unorm, Astc4x4UnormSrgb, Astc8x8Unorm,
        Astc8x8UnormSrgb, Bc7RgbaUnorm, Bc7RgbaUnormSrgb,
    ] {
        println!(
            "{f:?} {} {:?} {} {} {:?} {} {}",
            f.bytes_per_pixel(),
            f.block_size(),
            f.bytes_per_block(),
            f.is_compressed(),
            f.required_capability(),
            f.row_bytes(9),
            f.block_rows(9)
        );
    }
    use Capability::*;
    for bits in [0u32, 1, 0x20, 0x40, 0x841, 0xfff, u32::MAX] {
        let caps = Capabilities(bits);
        let has: Vec<bool> = [
            IndirectFirstInstance, MultiDrawIndirect, MultiDrawIndirectCount, TransientAttachments,
            ShaderF16, TextureCompressionAstc, TextureCompressionBc, TextureCompressionEtc2,
            TimestampQueries, FramebufferFetch, BaseInstance, SampleCountTwo,
        ]
        .into_iter()
        .map(|c| caps.has(c))
        .collect();
        println!("caps {bits:#x} {has:?} {}", caps.contains(Capabilities(0x41)));
    }
    use BlendFactor::*;
    let factors = [
        Zero, One, Src, OneMinusSrc, SrcAlpha, OneMinusSrcAlpha, Dst, OneMinusDst, DstAlpha,
        OneMinusDstAlpha, Constant, OneMinusConstant,
    ];
    for (i, src) in factors.into_iter().enumerate() {
        let dst = factors[(i * 5 + 3) % factors.len()];
        for alpha in [false, true] {
            let plain = BlendComponent {
                src: One,
                dst: Zero,
                operation: BlendOp::Add,
            };
            let picked = BlendComponent {
                src,
                dst,
                operation: BlendOp::Max,
            };
            let state = if alpha {
                BlendState {
                    color: plain,
                    alpha: picked,
                }
            } else {
                BlendState {
                    color: picked,
                    alpha: plain,
                }
            };
            println!("blend {src:?} {dst:?} alpha={alpha} {}", state.reads_constant());
        }
    }
    let example = decode(&encode(&Frame {
        commands: vec![],
        bytes: vec![],
    }))
    .unwrap();
    println!("{example:?}");
    for c in [
        Command::CreateBuffer(
            h(3),
            BufferDesc {
                size: 4,
                usage: BufferUsage::COPY_DST,
            },
        ),
        Command::CreateTextureView(h(9), h(2)),
        Command::Destroy(Kind::Sampler, h(4)),
        Command::EndRenderPass,
        Command::SetBindGroup(0, h(1)),
    ] {
        println!("key {:?}", create_key(&c));
    }
    println!("== trace recorder with a hidden surface");
    let texture = TextureDesc {
        size: Size {
            width: 4,
            height: 4,
        },
        format: Rgba8Unorm,
        usage: TextureUsage::RENDER_ATTACHMENT,
        samples: SampleCount::One,
        layers: 0,
    };
    let present = |n: u32, surface: u32| Command::Present {
        target: PresentTarget::Surface {
            surface: SurfaceId(surface),
            texture: h(n),
        },
    };
    let mut rec = Recorder::new(1, Capabilities(0));
    rec.attach(SurfaceId(7));
    rec.attach(SurfaceId(8));
    let mut ids = Submissions::default();
    for (shown, n) in [(true, 1), (false, 2), (false, 3), (true, 4)] {
        rec.set_visible(shown);
        let id = ids.submit(
            &mut rec,
            &Frame {
                commands: vec![
                    Command::CreateTexture(h(n), texture.clone()),
                    present(n, 7),
                    present(n, 8),
                    present(n, 7),
                ],
                bytes: vec![],
            },
        );
        println!("submitted {id:?} replies {}", rec.has_replies());
        if n % 2 == 0 {
            for r in rec.poll() {
                println!("{r:?} {:?}", r.body);
            }
        }
    }
    println!("frames {}", rec.frames().len());
}
