impl Resources {
    fn request(self, frame: &mut Frame, section: u32, key: ShaderKey, dim: u32, format: Format) {
        let mut words = [0; 770];
        let n = gp_engine::gp_create(section, dim, format as u32, &mut words).unwrap();
        assert_ne!(n, 0);
        for v in words[..n as usize].chunks_exact(10) {
            let at = v[1];
            let cmd = match v[0] {
                4 => Command::CreateBakedShaderModule(self.h(at), key, Capabilities::default()),
                0 => Command::CreateBuffer(
                    self.h(at),
                    BufferDesc {
                        size: u64::from(v[2]),
                        usage: BufferUsage(v[3]),
                    },
                ),
                1 => Command::CreateTexture(
                    self.h(at),
                    TextureDesc {
                        size: Size {
                            width: v[2],
                            height: v[3],
                        },
                        format: match v[4] {
                            0 => Format::Rgba8Unorm,
                            5 => Format::R8Unorm,
                            _ => {
                                assert_eq!(v[4], format as u32);
                                format
                            }
                        },
                        usage: TextureUsage(v[5]),
                        samples: SampleCount::One,
                        layers: 0,
                    },
                ),
                2 => Command::CreateTextureView(self.h(at), self.h(v[2])),
                5 => {
                    let mut layout = vec![];
                    if v[2] != 0 {
                        layout.push(BindingLayout {
                            binding: 0,
                            visibility: match v[2] {
                                1 => Stages::Vertex,
                                3 => Stages::VertexFragment,
                                _ => unreachable!(),
                            },
                            kind: BindingKind::Uniform,
                        });
                    }
                    for _ in 0..v[3] {
                        layout.push(BindingLayout {
                            binding: layout.len() as u32,
                            visibility: Stages::Fragment,
                            kind: BindingKind::Texture,
                        });
                    }
                    Command::CreateBindGroupLayout(self.h(at), layout)
                }
                6 => {
                    let mut bindings = vec![];
                    if v[3] != 0 {
                        bindings.push(Binding {
                            binding: 0,
                            resource: BindingResource::Buffer(
                                self.h(v[3] - 1),
                                v[4].into(),
                                v[5].into(),
                            ),
                        });
                    }
                    for view in &v[7..7 + v[6] as usize] {
                        bindings.push(Binding {
                            binding: bindings.len() as u32,
                            resource: BindingResource::Texture(self.h(*view)),
                        });
                    }
                    Command::CreateBindGroup(self.h(at), self.h(v[2]), bindings)
                }
                7 => Command::CreatePipelineLayout(
                    self.h(at),
                    v[3..3 + v[2] as usize].iter().map(|&x| self.h(x)).collect(),
                ),
                _ => unreachable!(),
            };
            frame.commands.push(cmd);
        }
    }

    fn pipeline_request(self, frame: &mut Frame, i: u32, format: Format) {
        let mut names = [0; 48];
        let mut d = [0; 12];
        assert!(gp_engine::gp_pipeline_desc(i, &mut d, &mut names).unwrap());
        let cut = d[10] as usize;
        let vertex = append(frame, &names[..cut]);
        let fragment = append(frame, &names[cut..cut + d[11] as usize]);
        let factor = |i| match i {
            0 => Zero,
            1 => One,
            3 => OneMinusSrc,
            4 => SrcAlpha,
            5 => OneMinusSrcAlpha,
            8 => DstAlpha,
            9 => OneMinusDstAlpha,
            10 => Constant,
            _ => unreachable!(),
        };
        let component = |i: usize| BlendComponent {
            src: factor(d[i]),
            dst: factor(d[i + 1]),
            operation: match d[i + 2] {
                0 => Add,
                2 => ReverseSubtract,
                _ => unreachable!(),
            },
        };
        let blend = (d[3] != 0).then(|| BlendState {
            color: component(4),
            alpha: component(7),
        });
        frame.commands.push(Command::CreateRenderPipeline(
            self.h(i),
            PipelineDesc {
                layout: self.h(d[0]),
                shader: self.h(d[1]),
                vertex_entry: vertex,
                fragment_entry: Some(fragment),
                vertices: (0..d[2]).map(|_| vertex_layout()).collect(),
                targets: vec![ColorTarget {
                    format,
                    blend,
                    write_mask: 15,
                }],
                depth: None,
                topology: Topology::TriangleList,
                strip_index: None,
                samples: SampleCount::One,
                cull: Cull::None,
                front: FrontFace::Ccw,
            },
        ));
    }

    fn releases(self, mask: u64, flags: u32) -> Frame {
        let kinds = [
            Kind::Buffer,
            Kind::Texture,
            Kind::TextureView,
            Kind::Sampler,
            Kind::ShaderModule,
            Kind::BindGroupLayout,
            Kind::BindGroup,
            Kind::PipelineLayout,
            Kind::RenderPipeline,
        ];
        let mut dst = [0; 139];
        let n = gp_engine::gp_destroy(mask, flags, &mut dst).unwrap();
        let commands = dst[..n as usize]
            .iter()
            .map(|w| Command::Destroy(kinds[(w >> 8) as usize], self.h(w & 255)))
            .collect();
        Frame {
            bytes: vec![],
            commands,
        }
    }
}
