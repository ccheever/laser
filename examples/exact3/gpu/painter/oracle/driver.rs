fn words(v: &[u32]) -> String {
    v.iter()
        .flat_map(|x| x.to_le_bytes())
        .map(|x| format!("{x:02x}"))
        .collect()
}
#[derive(Default)]
struct TurnTrace(Vec<u32>);
impl Device for TurnTrace {
    fn compiles_source(&self) -> bool {
        true
    }
    fn generation(&self) -> u32 {
        1
    }
    fn capabilities(&self) -> d::Capabilities {
        Default::default()
    }
    fn poll(&mut self) -> Vec<Reply> {
        self.0.push(0);
        vec![]
    }
    fn submit(&mut self, _: SubmissionId, _: &Frame) {
        self.0.push(2);
    }
}
pub fn driver_cases() {
    let key = ShaderKey([0; 32]);
    let painter = || Painter::new(key, 16, SubmissionId(10));
    for dim in [0, 1, 15, 16, 32, 128, 255, 256, 512, u32::MAX] {
        println!(
            "dim {dim} {}",
            painter().with_glyph_atlas_dim(dim).glyph_cache().dim()
        );
    }
    let mut list = PaintList::default();
    let mut path = Path::new();
    for i in 0..12 {
        path.move_to(0., i as f32 + 0.25)
            .line_to(2051., i as f32 + 0.25)
            .line_to(2051., i as f32 + 0.75)
            .line_to(0., i as f32 + 0.75)
            .close();
    }
    list.0.push(PainterCommand::Draw {
        path: Arc::new(path),
        rule: FillRule::NonZero,
        ink: Ink::Solid([1.; 4]),
        op: CompositeOp::SourceOver,
    });
    let replay =
        |w, h, list: &PaintList| Replay::new(Handle::new(1, 1), Handle::new(1, 1), w, h, list);
    let mut p = painter();
    let mut d = TurnTrace::default();
    let mut job = replay(32, 32, &list);
    for mode in 0..4 {
        let v = if mode == 0 {
            p.step(&mut d, &mut replay(32, 32, &PaintList::default()))
        } else if mode == 3 {
            p.trim_step(&mut d)
        } else {
            p.step(&mut d, &mut job)
        };
        let progress = v.unwrap() as u32;
        println!("turn {} {progress} {}", mode == 3, words(&d.0));
        d.0.clear();
    }
    for keys in [0u32, 1, 3, 7] {
        for needed in 0..8u32 {
            let mut p = painter();
            if keys & 1 != 0 {
                p = p.with_destination(key);
            }
            if keys & 2 != 0 {
                p = p.with_glyph_shader(key);
            }
            if keys & 4 != 0 {
                p = p.with_blur_shader(key);
            }
            let mut j = replay(16, 16, &list);
            j.reads = needed & 1 != 0;
            j.uses_glyphs = needed & 2 != 0;
            j.uses_blur = needed & 4 != 0;
            let mut f = Frame {
                commands: vec![],
                bytes: vec![],
            };
            let code = match p.encode_step(1, &mut j, &mut f) {
                Err(x) if x.contains("destination") => 16,
                Err(x) if x.contains("glyph") => 32,
                Err(x) if x.contains("blur") => 64,
                Err(x) => panic!("{x}"),
                Ok(_) => f.commands.iter().fold(0, |bits, c| {
                    if let Command::CreateBakedShaderModule(h, _, _) = c {
                        bits | [8, 1, 2, 4][(h.index - 16) as usize]
                    } else {
                        bits
                    }
                }),
            };
            println!("setup {keys} {needed} {code}");
        }
    }
    for (w, h) in [(1, 1), (1024, 2), (2051, 12), (2048, 12), (123, 5)] {
        for slot in 0..2 {
            let mut p = painter().with_blur_shader(key);
            let mut l = list.clone();
            if slot == 1 {
                l.blur_rect(0, 0, w, h, 4., None);
            }
            let mut j = replay(w, h, &l);
            if slot != 0 {
                p.slots[0] = Some(SubmissionId(2));
            }
            let mut f = Frame {
                commands: vec![],
                bytes: vec![],
            };
            p.encode_step(1, &mut j, &mut f).unwrap();
            let mut src = vec![slot, 2048, w, h, 0, 0, 0];
            let mut dst = vec![];
            for cmd in f.commands {
                match cmd {
                    Command::WriteTexture(t, r, b, pitch, _) => {
                        assert_eq!(t.index, 16);
                        dst.extend([0, src[4], b.length, 0, r.x, r.y, r.width, r.height, pitch]);
                        src[4] += b.length;
                    }
                    Command::WriteBuffer {
                        buffer,
                        offset,
                        bytes,
                    } => {
                        let id = buffer.index - 16;
                        let mut row = [2 + id, 0, bytes.length, id, offset as u32, 0, 0, 0, 0];
                        if id == 0 {
                            src[5] = bytes.length;
                        }
                        if id == 1 {
                            let data = &f.bytes[bytes.offset as usize..];
                            row[6] = u32::from_le_bytes(data[..4].try_into().unwrap());
                            row[7] = u32::from_le_bytes(data[4..8].try_into().unwrap());
                        }
                        if id == 2 {
                            src[6] = bytes.length / 512;
                        }
                        dst.extend(row);
                    }
                    _ => {}
                }
            }
            println!("upload {} {}", words(&src), words(&dst));
        }
    }
    for n in [0, 1, 7, 128] {
        let mut q = BatchQueue::new((0..n).collect());
        let mut dst = vec![];
        for _ in 0..=n {
            dst.push(q.front().copied().unwrap_or(u32::MAX));
            dst.push(q.pop_front().unwrap_or(u32::MAX));
        }
        println!("queue {n} {}", words(&dst));
    }
}

pub fn merge_cases() {
    let list = PaintList(vec![PainterCommand::Draw {
        path: Arc::new(Path::rect(1., 1., 3., 1.)),
        rule: FillRule::NonZero,
        ink: Ink::Solid([1.; 4]),
        op: CompositeOp::SourceOver,
    }]);
    for i in 0..6 {
        let mut job = Replay::new(Handle::new(1, 1), Handle::new(1, 1), 8, 8, &list);
        let mut second = Replay::new(Handle::new(1, 1), Handle::new(1, 1), 8, 8, &list);
        let a = &mut job.batches[0];
        let b = &mut second.batches[0];
        match i {
            0 => {}
            1 => b.scissor.width = 6,
            2 => b.pipeline = 1,
            3 => {
                a.constant = Some([0.; 4]);
                b.constant = Some([-0.; 4]);
            }
            4 => {
                a.constant = Some([0.; 4]);
                b.constant = Some([1.; 4]);
            }
            _ => b.constant = Some([0.; 4]),
        }
        let fields = |v: &Batch| {
            let r = &v.scissor;
            let mut d = vec![
                v.pipeline,
                0,
                r.x,
                r.y,
                r.width,
                r.height,
                v.constant.is_some() as u32,
            ];
            d.extend(v.constant.unwrap_or_default().map(f32::to_bits));
            words(&d)
        };
        let src = (fields(a), fields(b));
        job.batches.append(&mut second.batches);
        let mut p = Painter::new(ShaderKey([0; 32]), 16, SubmissionId(10));
        let mut f = Frame {
            commands: vec![],
            bytes: vec![],
        };
        p.encode_step(1, &mut job, &mut f).unwrap();
        let draws = f
            .commands
            .iter()
            .filter(|c| matches!(c, Command::Draw(..)))
            .count();
        println!("merge {} {} {}", src.0, src.1, draws == 1);
    }
    for width in [2047, 2048, 2049, 2051] {
        let mut job = Replay::new(Handle::new(1, 1), Handle::new(1, 1), 8, 8, &list);
        job.batches[0].spans = (0..700)
            .map(|y| RowSpan {
                x: 0,
                y,
                width,
                bytes: vec![127; width as usize],
            })
            .collect::<Vec<_>>()
            .into_iter();
        let mut p = Painter::new(ShaderKey([0; 32]), 16, SubmissionId(10));
        let mut f = Frame {
            commands: vec![],
            bytes: vec![],
        };
        p.encode_step(1, &mut job, &mut f).unwrap();
        let last = f
            .commands
            .iter()
            .find_map(|c| {
                if let Command::WriteBuffer { buffer, bytes, .. } = c
                    && buffer.index == 16
                {
                    let end = (bytes.offset + bytes.length - 36 + 8) as usize;
                    Some(f32::from_le_bytes(f.bytes[end..end + 4].try_into().unwrap()) as u32)
                } else {
                    None
                }
            })
            .unwrap();
        println!("advance {width} {last} {}", job.batches[0].leading);
    }
}

pub fn capacity_cases() {
    let key = ShaderKey([0; 32]);
    let painter = || {
        Painter::new(key, 16, SubmissionId(10))
            .with_glyph_shader(key)
            .with_blur_shader(key)
    };
    let mut list = PaintList::default();
    list.blur_rect(0, 0, 8, 8, 2., None);
    let replay = || Replay::new(Handle::new(1, 1), Handle::new(1, 1), 8, 8, &list);
    for (count, len) in [
        (0, 1),
        (15, 0),
        (16, 0),
        (0, 1032192),
        (0, 1032193),
        (1, 1032192),
    ] {
        let mut job = replay();
        let batch = &mut job.batches[0];
        let mut tile = batch.blur_tiles.take().unwrap().pop_front().unwrap();
        tile.clip_mask = Some(vec![255; 1]);
        let mut tiles = VecDeque::from(vec![tile.clone(); count]);
        tile.clip_mask = (len > 0).then(|| vec![255; len]);
        tiles.push_back(tile);
        batch.blur_tiles = Some(BatchQueue::new(tiles));
        let mut f = Frame {
            commands: vec![],
            bytes: vec![],
        };
        let _ = painter().encode_step(1, &mut job, &mut f);
        println!("room {count} {len} {}", job.batches.is_empty());
    }
    for format in [GlyphFormat::Alpha8, GlyphFormat::Rgba8] {
        for width in [3, 256] {
            for busy in [false, true] {
                let mut p = painter();
                let mut job = replay();
                let batch = &mut job.batches[0];
                batch.blur_tiles = None;
                job.uses_blur = false;
                job.uses_glyphs = true;
                let bitmap = Arc::new(GlyphBitmap {
                    width,
                    height: 2,
                    bearing_x: 0,
                    bearing_y: 0,
                    format,
                    pixels: vec![128; 2048],
                });
                let g = PreparedGlyph {
                    key: GlyphKey {
                        face_index: 0,
                        gid: 42,
                        size_bits: 10f32.to_bits(),
                    },
                    screen_x: 0.,
                    screen_y: 1.,
                    color: [1.; 4],
                    bitmap,
                };
                batch.glyphs = Some(BatchQueue::new(VecDeque::from([g])));
                if busy {
                    job.last = Some(SubmissionId(3));
                    p.slots[1] = job.last;
                }
                let mut f = Frame {
                    commands: vec![],
                    bytes: vec![],
                };
                let (progress, _) = p.encode_step(1, &mut job, &mut f).unwrap();
                println!(
                    "finish {} {} {busy} {busy} {}",
                    progress == Progress::Submitted,
                    job.batches.is_empty(),
                    if progress == Progress::Submitted {
                        0
                    } else if progress == Progress::Complete {
                        2
                    } else {
                        1
                    }
                );
                if progress != Progress::Submitted {
                    continue;
                }
                let mut src = vec![0, 2048, 8, 8, 0, 36, 0, format as u32, 0, 0, width + 1, 3];
                let mut pipe = 0;
                let mut origin = 0;
                let mut dst = vec![];
                for c in f.commands {
                    match c {
                        Command::SetPipeline(p) => pipe = p.index - 16,
                        Command::WriteBuffer { buffer, bytes, .. } if buffer.index == 16 => {
                            let at = bytes.offset as usize + 16;
                            origin = u32::from_le_bytes(f.bytes[at..at + 4].try_into().unwrap());
                            dst.extend([2, 0, bytes.length, 0, 0, 0, 0, 0, 0]);
                        }
                        Command::WriteTexture(t, r, b, pitch, _) => {
                            src[8] = r.x;
                            src[9] = r.y;
                            dst.extend([
                                1,
                                0,
                                b.length,
                                t.index - 16,
                                r.x,
                                r.y,
                                r.width,
                                r.height,
                                pitch,
                            ]);
                        }
                        Command::WriteBuffer {
                            buffer,
                            offset,
                            bytes,
                        } => {
                            let id = buffer.index - 16;
                            let dim = if id == 1 { 8f32.to_bits() } else { 0 };
                            dst.extend([
                                2 + id,
                                0,
                                bytes.length,
                                id,
                                offset as u32,
                                0,
                                dim,
                                dim,
                                0,
                            ]);
                        }
                        _ => {}
                    }
                }
                println!("placed {} {} {} {pipe} {origin}", src[7], src[8], src[9]);
                println!("upload {} {}", words(&src), words(&dst));
            }
        }
    }
}

pub fn command_cases() {
    let path = Path::rect(0., 0., 4., 4.);
    let rule = FillRule::NonZero;
    let transform = Transform::identity();
    let ink = Ink::Solid([1.; 4]);
    let color = Color {
        r: 4,
        g: 5,
        b: 6,
        a: 255,
    };
    let op = CompositeOp::Multiply;
    let mut list = PaintList(vec![
        PainterCommand::Save,
        PainterCommand::Restore,
        PainterCommand::Draw {
            path: Arc::new(path.clone()),
            rule,
            ink: ink.clone(),
            op,
        },
        PainterCommand::Clip {
            path: path.clone(),
            rule,
            transform,
        },
        PainterCommand::Blurred {
            path: Arc::new(path.clone()),
            rule,
            ink,
            sigma: 2.,
        },
    ]);
    for p in [Path::new(), path] {
        for op in [CompositeOp::SourceOver, op] {
            list.0.push(PainterCommand::Fill {
                path: p.clone(),
                rule,
                transform,
                color,
                alpha: 1.,
                op,
            });
            list.0.push(PainterCommand::Stroke {
                path: p.clone(),
                style: StrokeStyle::default(),
                transform,
                color,
                alpha: 1.,
                op,
            });
        }
    }
    list.glyph_doc([0., 0.], ExglDoc::default(), color);
    list.blur_rect(0, 0, 8, 8, 1., None);
    list.blur_rect(0, 0, 8, 8, -2., None);
    for cmd in list.0 {
        let (tag, v) = command_words(&cmd, 0);
        let one = PaintList(vec![cmd]);
        let h = Handle::new(1, 1);
        for overlay in [false, true] {
            let job = if overlay {
                Replay::build::<true>(h, Handle::new(1, 1), 8, 8, &one, None)
            } else {
                Replay::new(h, Handle::new(1, 1), 8, 8, &one)
            };
            let code = match job.refused {
                Some(x) if x.contains("Overlays") => 2,
                Some(x) if x.contains("rasterizer") => 4,
                Some(x) if x.contains("sigma") => 5,
                None if (tag == 5 || tag == 6) && job.batches.is_empty() => 1,
                None => 0,
                v => panic!("{v:?}"),
            };
            let mut src = vec![tag, v.len() as u32];
            src.extend(&v);
            println!("command {} {overlay} {code}", words(&src));
        }
    }
}

pub fn byte_cases() {
    let mut frame = Frame {
        commands: vec![],
        bytes: vec![],
    };
    for n in [1, 0, 9, 16, 11, 45] {
        let data = (0..n).map(|i| i * 5 + 2).collect::<Vec<u8>>();
        let before = frame.bytes.len();
        let r = crate::resources::append(&mut frame, &data);
        println!(
            "bytes {before} {} {} {}",
            r.offset,
            r.length,
            frame
                .bytes
                .iter()
                .map(|x| format!("{x:02x}"))
                .collect::<String>()
        );
    }
}
