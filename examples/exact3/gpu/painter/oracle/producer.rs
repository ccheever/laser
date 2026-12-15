pub fn producer_cases() {
    for mask in [false, true] {
        let mut list = PaintList::default();
        list.blur_rect(
            45,
            34,
            41,
            20,
            3.,
            mask.then_some(Color {
                r: 30,
                g: 55,
                b: 85,
                a: 130,
            }),
        );
        let mut job = Replay::new(Handle::new(1, 1), Handle::new(1, 1), 200, 160, &list);
        let batch = &mut job.batches[0];
        let mut tile = batch.blur_tiles.take().unwrap().pop_front().unwrap();
        tile.clip_mask = mask.then(|| vec![55; 820]);
        let src = pair_source(&tile, [200, 160], mask.then_some(2097152));
        batch.blur_tiles = Some(BatchQueue::new(VecDeque::from([tile])));
        let key = ShaderKey([0; 32]);
        let mut p = Painter::new(key, 16, SubmissionId(10)).with_blur_shader(key);
        if mask {
            p.slots[0] = Some(SubmissionId(3));
        }
        let mut f = Frame {
            commands: vec![],
            bytes: vec![],
        };
        p.encode_step(1, &mut job, &mut f).unwrap();
        for c in f.commands {
            if let Command::WriteBuffer { buffer, bytes, .. } = c
                && buffer.index == 18
            {
                let b = &f.bytes[bytes.offset as usize..(bytes.offset + bytes.length) as usize];
                println!(
                    "pair {} {}",
                    words(&src),
                    b.iter().map(|x| format!("{x:02x}")).collect::<String>()
                );
            }
        }
    }
    for mask in [false, true] {
        for prefix in [0, 1, 5] {
            let list = PaintList(vec![PainterCommand::Draw {
                path: Arc::new(Path::rect(1., 1., 3., 1.)),
                rule: FillRule::NonZero,
                ink: Ink::Solid([1.; 4]),
                op: CompositeOp::SourceOver,
            }]);
            let mut job = Replay::new(Handle::new(1, 1), Handle::new(1, 1), 200, 160, &list);
            let batch = &mut job.batches[0];
            batch.spans = vec![RowSpan {
                x: 3,
                y: 9,
                width: 11,
                bytes: if mask { vec![32; 11] } else { vec![] },
            }]
            .into_iter();
            batch.leading = prefix;
            let mut p = Painter::new(ShaderKey([0; 32]), 16, SubmissionId(10));
            p.slots[0] = Some(SubmissionId(3));
            let mut f = Frame {
                commands: vec![],
                bytes: vec![],
            };
            p.encode_step(1, &mut job, &mut f).unwrap();
            for c in f.commands {
                if let Command::WriteBuffer { buffer, bytes, .. } = c
                    && buffer.index == 16
                {
                    let data = &f.bytes[bytes.offset as usize..];
                    let field = |i: usize| u32::from_le_bytes(data[i..i + 4].try_into().unwrap());
                    let dst = [
                        f32::from_bits(field(0)) as u32,
                        f32::from_bits(field(8)) as u32,
                        field(16),
                        job.batches.front().map_or(0, |b| b.leading),
                        0,
                    ];
                    println!("work {prefix} {} {}", mask as u32, words(&dst));
                }
            }
        }
    }
}
