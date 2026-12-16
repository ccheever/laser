mod reference {
    include!("original.rs");
    include!("preflight.rs");
    #[derive(Clone, Copy, PartialEq)]
    struct TextureUsage(u32);
    impl TextureUsage {
        const RENDER_ATTACHMENT: Self = Self(8);
        const TRANSIENT: Self = Self(16);
        fn contains(self, o: Self) -> bool {
            self.0 & o.0 == o.0
        }
    }
    impl std::ops::BitOr for TextureUsage {
        type Output = Self;
        fn bitor(self, o: Self) -> Self {
            Self(self.0 | o.0)
        }
    }
    struct TextureDesc {
        usage: TextureUsage,
        layers: u32,
    }
    enum ColorLoad {
        Clear(u32),
        Load,
    }
    #[derive(PartialEq)]
    enum Store {
        Discard,
        Store,
    }
    struct Attachment {
        load: ColorLoad,
        store: Store,
    }
    struct Size {
        width: u32,
        height: u32,
    }
    struct Rect {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    }
    #[derive(Clone, Copy, PartialEq)]
    enum IndexFormat {
        Uint16,
        Uint32,
    }
    #[derive(Clone, Copy)]
    enum VertexFormat {
        Float32,
        Float32x2,
        Float32x3,
        Float32x4,
        Uint32,
        Unorm8x4,
    }
    #[derive(Clone, Copy)]
    enum VertexStep {
        Vertex,
        Instance,
    }
    struct Attr {
        format: VertexFormat,
        offset: u64,
    }
    struct Layout {
        attributes: Vec<Attr>,
        step: VertexStep,
        stride: u64,
    }
    struct PipelineDesc {
        vertices: Vec<Layout>,
    }
    struct Checks {
        indexed: Option<(IndexFormat, u64)>,
        vertices: [Option<u64>; 16],
        max_threads: [u32; 3],
        max_total_threads: u64,
    }
    pub fn harvest() {
        preflight_cases();
        let mut t = Checks {
            indexed: None,
            vertices: [None; 16],
            max_threads: [4, 5, 6],
            max_total_threads: 60,
        };
        for usage in [0, 1, 8, 16, 23, 24, 25, 40, 56, u32::MAX] {
            for (levels, layers) in [(0, 0), (1, 0), (2, 0), (1, 1)] {
                let d = TextureDesc {
                    usage: TextureUsage(usage),
                    layers,
                };
                let ok = texture_descriptor(&d, levels).is_ok();
                println!(
                    "gm_validation_texture(usage: {usage}, op: 0, levels: {levels}, layers: {layers}, clear: false, discard: false)=={ok}"
                );
                let clear = levels == 1;
                let discard = layers == 0;
                let a = Attachment {
                    load: if clear {
                        ColorLoad::Clear(0)
                    } else {
                        ColorLoad::Load
                    },
                    store: if discard {
                        Store::Discard
                    } else {
                        Store::Store
                    },
                };
                let ok = attachment(&d, a).is_ok();
                println!(
                    "gm_validation_texture(usage: {usage}, op: 1, levels: 0, layers: 0, clear: {clear}, discard: {discard})=={ok}"
                );
            }
            let ok = !is_transient(&TextureDesc {
                usage: TextureUsage(usage),
                layers: 0,
            });
            println!(
                "gm_validation_texture(usage: {usage}, op: 2, levels: 0, layers: 0, clear: true, discard: true)=={ok}"
            );
        }
        for (x, y, w, h) in [
            (1, 2, 3, 4),
            (2, 2, 3, 4),
            (1, 3, 3, 4),
            (u32::MAX, 0, 1, 1),
            (0, u32::MAX, 1, 1),
            (0, 0, 0, 0),
            (1, 2, 2, 3),
        ] {
            let ok = clip(
                Rect {
                    x,
                    y,
                    width: w,
                    height: h,
                },
                Size {
                    width: 4,
                    height: 6,
                },
            )
            .is_ok();
            println!(
                "gm_validation_clip(x: {x}, y: {y}, w: {w}, h: {h}, width: 4, height: 6)=={ok}"
            );
        }
        for [a, b, c] in [[4, 5, 6], [1024; 3], [u32::MAX; 3]] {
            t.max_threads = [a, b, c];
            for (x, y, z, cap) in [
                (0, 1, 1, 60),
                (1, 0, 1, 60),
                (1, 1, 0, 60),
                (4, 5, 3, 59),
                (4, 5, 3, 60),
                (4, 5, 3, 61),
                (5, 1, 1, 60),
                (1, 6, 1, 60),
                (1, 1, 7, 60),
                (1, 1, 6, 60),
                (64, 32, 1, 1024),
                (4, 1, 1, 1024),
                (a, b, c, u64::MAX),
                (a, b, c, u64::MAX - 1),
            ] {
                t.max_total_threads = cap;
                let ok = t.threads(x, y, z).is_ok();
                println!(
                    "gm_validation_threads(x: {x}, y: {y}, z: {z}, a: {a}, b: {b}, c: {c}, cap: {cap})=={ok}"
                );
            }
        }
        use VertexFormat::*;
        for bound in [31, 32, 33] {
            t.vertices[0] = Some(bound);
            let p = PipelineDesc {
                vertices: vec![Layout {
                    step: VertexStep::Vertex,
                    stride: 16,
                    attributes: vec![],
                }],
            };
            let ok = t.draw_bounds(&p, false, 3, 2).is_ok();
            println!("gm_test_header(bound: {bound})=={ok}");
        }
        for limit in [3, 4, 5] {
            t.vertices[0] = Some(32);
            t.vertices[1] = Some(limit);
            let p = PipelineDesc {
                vertices: vec![
                    Layout {
                        step: VertexStep::Vertex,
                        stride: 16,
                        attributes: vec![],
                    },
                    Layout {
                        step: VertexStep::Instance,
                        stride: 0,
                        attributes: vec![Attr {
                            format: Float32,
                            offset: 0,
                        }],
                    },
                ],
            };
            let ok = t.draw_bounds(&p, false, 3, 2).is_ok();
            println!("gm_test_empty_layout(bound: {limit})=={ok}");
        }
        for limit in [3, 4, 5] {
            t.vertices[0] = Some(4);
            t.vertices[1] = Some(limit);
            let p = PipelineDesc {
                vertices: vec![
                    Layout {
                        step: VertexStep::Vertex,
                        stride: 0,
                        attributes: vec![Attr {
                            format: Float32,
                            offset: 0,
                        }],
                    },
                    Layout {
                        step: VertexStep::Instance,
                        stride: 0,
                        attributes: vec![Attr {
                            format: Float32,
                            offset: 0,
                        }],
                    },
                ],
            };
            let ok = t.draw_bounds(&p, false, 3, 2).is_ok();
            println!("gm_test_pair(bound: {limit})=={ok}");
        }
        for tag in [Float32, Float32x2, Float32x3, Float32x4, Uint32, Unorm8x4] {
            let bound = vertex_bytes(tag) + 36;
            for (indexed, wide, size, instance, stride, offset, limit) in [
                (false, false, 0, false, 16, 4, bound),
                (false, false, 0, false, 16, 4, bound - 1),
                (false, false, 0, true, 16, 4, bound - 16),
                (false, false, 0, true, 16, 4, bound - 17),
                (true, false, 5, false, 16, 4, 0),
                (true, false, 6, false, 16, 4, 0),
                (true, true, 11, true, 16, 4, 0),
                (true, true, 12, true, 16, 4, 0),
                (true, true, 12, true, 16, 4, bound),
                (false, false, 0, false, u64::MAX, 0, u64::MAX),
                (false, false, 0, false, 0, u64::MAX, u64::MAX),
                (false, false, 0, false, 1, 4, 2),
                (false, false, 0, true, 0, 4, bound),
                (false, false, 0, false, 16, 4, 31),
                (false, false, 0, false, 16, 4, 32),
            ] {
                t.indexed = Some((
                    if wide {
                        IndexFormat::Uint32
                    } else {
                        IndexFormat::Uint16
                    },
                    size,
                ));
                t.vertices[0] = Some(limit);
                let p = PipelineDesc {
                    vertices: vec![Layout {
                        step: if instance {
                            VertexStep::Instance
                        } else {
                            VertexStep::Vertex
                        },
                        stride,
                        attributes: vec![
                            Attr {
                                format: Float32,
                                offset: 0,
                            },
                            Attr {
                                format: tag,
                                offset,
                            },
                        ],
                    }],
                };
                let want = match t.draw_bounds(&p, indexed, 3, 2) {
                    Ok(()) => 0,
                    Err(s) if s.starts_with("draw index ") => 1,
                    Err(s) if s.starts_with("draw vertex ") => 2,
                    Err(s) if s.starts_with("draw instance ") => 3,
                    Err(e) => panic!("{e}"),
                };
                println!(
                    "gm_test_draw(indexed: {indexed}, wide: {wide}, size: {size}, step: {}, stride: {stride}, bound: {limit}, tag: {}, offset: {offset})=={want}",
                    instance as u32, tag as u32
                );
            }
        }
    }
}
fn main() {
    reference::harvest()
}
