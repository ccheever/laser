pub fn resource_cases() {
    use d::{BindingKind, BindingResource, Kind, Stages};
    let owner = Resources {
        base: 0,
        generation: 1,
    };
    for section in 0..4 {
        for (dim, format) in [(32, Format::Rgba8Unorm), (2048, Format::Bgra8Unorm)] {
            let mut f = Frame {
                commands: vec![],
                bytes: vec![],
            };
            let key = ShaderKey([0; 32]);
            match section {
                0 => owner.setup(&mut f, key, dim),
                1 => owner.create_scratch(&mut f, key, format),
                2 => owner.create_glyph_resources(&mut f, key, dim),
                _ => owner.create_blur_resources(&mut f, key, format),
            };
            let mut words = vec![];
            for cmd in f.commands {
                let mut row = match cmd {
                    Command::CreateBakedShaderModule(h, _, _) => {
                        vec![Kind::ShaderModule as u32, h.index]
                    }
                    Command::CreateTexture(h, t) => vec![
                        Kind::Texture as u32,
                        h.index,
                        t.size.width,
                        t.size.height,
                        t.format as u32,
                        t.usage.0,
                    ],
                    Command::CreateTextureView(h, t) => {
                        vec![Kind::TextureView as u32, h.index, t.index]
                    }
                    Command::CreateBuffer(h, b) => {
                        vec![Kind::Buffer as u32, h.index, b.size as u32, b.usage.0]
                    }
                    Command::CreateBindGroupLayout(h, v) => {
                        let mut r = vec![Kind::BindGroupLayout as u32, h.index, 0, 0];
                        for (i, b) in v.into_iter().enumerate() {
                            assert_eq!(b.binding, i as u32);
                            match b.kind {
                                BindingKind::Uniform => r[2] = b.visibility as u32 + 1,
                                BindingKind::Texture => {
                                    assert!(matches!(b.visibility, Stages::Fragment));
                                    r[3] += 1
                                }
                                _ => unreachable!(),
                            }
                        }
                        r
                    }
                    Command::CreateBindGroup(h, l, v) => {
                        let mut r = vec![Kind::BindGroup as u32, h.index, l.index, 0, 0, 0, 0];
                        for (i, b) in v.into_iter().enumerate() {
                            assert_eq!(b.binding, i as u32);
                            match b.resource {
                                BindingResource::Buffer(t, o, n) => {
                                    r[3] = t.index + 1;
                                    r[4] = o as u32;
                                    r[5] = n as u32;
                                }
                                BindingResource::Texture(v) => {
                                    r[6] += 1;
                                    r.push(v.index)
                                }
                                _ => unreachable!(),
                            }
                        }
                        r
                    }
                    Command::CreatePipelineLayout(h, v) => {
                        let mut r = vec![Kind::PipelineLayout as u32, h.index, v.len() as u32];
                        r.extend(v.iter().map(|g| g.index));
                        r
                    }
                    _ => unreachable!(),
                };
                row.resize(10, 0);
                words.extend(row)
            }
            println!(
                "create {section} {dim} {} {}",
                format as u32,
                packed(&words)
            );
        }
    }
    for flags in 0..8 {
        for mask in [0u64, 5, 0x1fffffffff] {
            let f = owner.destroy(mask, flags & 1 != 0, flags & 2 != 0, flags & 4 != 0);
            let mut words = vec![];
            for c in f.commands {
                let Command::Destroy(k, h) = c else {
                    unreachable!()
                };
                words.push((k as u32) * 256 + h.index);
            }
            println!("destroy {mask} {flags} {}", packed(&words));
        }
    }
    for i in 0..37 {
        let mut f = Frame {
            commands: vec![],
            bytes: vec![],
        };
        owner.create_pipeline(&mut f, i, Format::Bgra8Unorm);
        let Command::CreateRenderPipeline(h, p) = f.commands.pop().unwrap() else {
            unreachable!()
        };
        assert_eq!(h.index, i);
        let b = p.targets.into_iter().next().unwrap().blend;
        let mut words = vec![
            p.layout.index,
            p.shader.index,
            p.vertices.len() as u32,
            b.is_some() as u32,
        ];
        if let Some(b) = b {
            for c in [b.color, b.alpha] {
                words.extend([c.src as u32, c.dst as u32, c.operation as u32]);
            }
        } else {
            words.extend([0; 6]);
        }
        words.extend([p.vertex_entry.length, p.fragment_entry.unwrap().length]);
        println!("descriptor {i} {} {}", packed(&words), hex(&f.bytes));
    }
}
