fn hex(v: &[u8]) -> String {
    v.iter().map(|b| format!("{b:02x}")).collect()
}
fn snapshot(p: &Painter) -> String {
    let words = p.state_words();
    hex(&words[..words.len() - 3]
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .collect::<Vec<_>>())
}

pub fn engine_cases() {
    for (i, wgsl) in [PAINTER_WGSL, DESTINATION_WGSL, GLYPH_WGSL, BLUR_WGSL]
        .iter()
        .enumerate()
    {
        println!("shader {i} {}", hex(wgsl.as_bytes()));
    }
    let layout = vertex_layout();
    let mut fields = vec![layout.stride as u32, layout.step as u32];
    for a in layout.attributes {
        fields.extend([a.format as u32, a.offset as u32, a.location]);
    }
    println!(
        "layout {}",
        hex(&fields
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>())
    );
    for i in 0..37 {
        println!("pipeline {i} {}", crate::resources::pipeline(i));
    }
    for slot in 0..2 {
        for tile in 0..16 {
            for v in [false, true] {
                println!(
                    "offset {slot} {tile} {v} {} {}",
                    crate::resources::blur_group_offset(slot, tile, v),
                    crate::resources::blur_uniform_offset(slot, tile, v)
                );
            }
        }
    }
    for used in [
        0,
        36,
        16368,
        16369,
        524252,
        524253,
        1048560,
        1048561,
        u32::MAX,
    ] {
        println!("capacity {used} {}", atlas_capacity(used));
    }
    for (instances, atlas) in [
        (0, 0),
        (0, 1032192),
        (0, 1032193),
        (524252, 0),
        (524253, 0),
        (16368, 1032192),
    ] {
        println!("fits {instances} {atlas} {}", fits(instances, atlas));
    }
    let list = PaintList(vec![PainterCommand::Draw {
        path: Arc::new(Path::rect(0., 0., 4., 4.)),
        rule: FillRule::NonZero,
        ink: Ink::Solid([0.5; 4]),
        op: CompositeOp::SourceOver,
    }]);
    // Each event records pre-state, acceptance and the new state including
    // pending creation deltas. Only IDs present in a live pair are meaningful.
    for (base, steps) in [
        (
            16,
            &[
                (6, 0, 0),
                (7, 0, 0),
                (2, 10, 0),
                (7, 0, 0),
                (6, 0, 0),
                (1, 11, 0),
                (3, 11, 11),
                (7, 0, 0),
                (1, 12, 0),
            ][..],
        ),
        (
            16,
            &[
                (6, 0, 0),
                (6, 0, 0),
                (8, 10, 98),
                (11, 98, 0),
                (6, 0, 0),
                (6, 0, 0),
                (8, 11, 100),
                (12, 100, 0),
                (13, 101, 98),
                (7, 0, 0),
                (11, 12, 0),
            ],
        ),
        (
            16,
            &[
                (6, 0, 0),
                (1, 10, 0),
                (3, 10, 90),
                (1, 99, 0),
                (4, 10, 0),
                (7, 0, 0),
                (9, 0, 0),
                (6, 0, 0),
                (14, 10, 0),
            ],
        ),
        (u32::MAX - 2, &[(6, 0, 0)]),
        (
            u32::MAX - crate::resources::HANDLE_STRIDE,
            &[
                (6, 0, 0),
                (1, 10, 0),
                (3, 10, 10),
                (7, 0, 0),
                (1, 11, 0),
                (6, 0, 0),
            ],
        ),
    ] {
        let mut p = Painter::new(ShaderKey([0; 32]), base, SubmissionId(10));
        let replay = || Replay::new(Handle::new(1, 1), Handle::new(1, 1), 8, 8, &list);
        let mut job = replay();
        let mut frame = Frame {
            commands: vec![],
            bytes: vec![],
        };
        for &(event, sub, tag) in steps {
            let before = snapshot(&p);
            let mut answer = 0;
            match event {
                6 | 7 => {
                    let result = if event == 7 {
                        p.encode_trim_step(&mut frame)
                    } else {
                        job = replay();
                        p.encode_step(1, &mut job, &mut frame)
                    };
                    answer = match result {
                        Ok((Progress::Submitted, Some(id))) => {
                            assert_eq!(id.0 + 1, p.next);
                            0
                        }
                        Ok((Progress::Pending, None)) => 2,
                        Ok((Progress::Complete, None)) => 3,
                        Err(err) if err.contains("exhausted") => 5,
                        Err(_) => 6,
                        _ => unreachable!(),
                    };
                }
                8 => p.rebind_external_submission(
                    SubmissionId(sub),
                    SubmissionId(tag),
                    &mut job,
                    &mut frame,
                ),
                9 => p.reset_for_generation(),
                _ => {
                    let body = match event % 10 {
                        1 => ReplyBody::Committed,
                        2 => ReplyBody::Refused(d::Refusal {
                            command_index: 0,
                            reason: "injected refusal".into(),
                        }),
                        3 => ReplyBody::Readback {
                            id: tag,
                            format: Format::R8Unorm,
                            width: 1,
                            height: 1,
                            bytes: vec![0],
                        },
                        4 => ReplyBody::DeviceLost { generation: 1 },
                        _ => unreachable!(),
                    };
                    let r = Reply {
                        generation: 1,
                        submission: SubmissionId(sub),
                        body,
                    };
                    let _ = if event > 10 {
                        p.observe_embedded_replies(&[r])
                    } else {
                        p.observe_replies([r])
                    };
                    answer = p.take_other_replies().len();
                }
            }
            println!(
                "session {before} {event} {sub} {tag} {answer} {} {} {}",
                snapshot(&p),
                p.can_encode(),
                p.charged_bytes()
            );
        }
    }
    let mut p = Painter::new(ShaderKey([0; 32]), 16, SubmissionId(10));
    let mut job = Replay::new(Handle::new(1, 1), Handle::new(1, 1), 8, 8, &list);
    let mut frame = Frame {
        commands: vec![],
        bytes: vec![],
    };
    p.encode_step(1, &mut job, &mut frame).unwrap();
    for cmd in frame.commands {
        if let Command::WriteBuffer { bytes, .. } = cmd
            && bytes.length == 4 * 36
        {
            for (y, chunk) in frame.bytes[bytes.offset as usize..][..144]
                .chunks_exact(36)
                .enumerate()
            {
                println!("instance {} {}", (y as f32).to_bits(), hex(chunk));
            }
        }
    }
}

pub fn ink_cases() {
    for rgba in [
        0u32,
        0xffff_ffff,
        0x1956_8892,
        0xfe7b_32ff,
        0xffff_ff00,
        0x0102_0304,
    ] {
        let [r, g, b, a] = rgba.to_be_bytes();
        let c = Color { r, g, b, a };
        for alpha in [-1., 0., 0.625, 1., 2., -0., f32::INFINITY, f32::NEG_INFINITY,
            f32::from_bits(0x7fc00001), f32::from_bits(0xff800001), f32::from_bits(1)] {
            let ink = Ink::solid(c, alpha);
            for floor in [true, false] {
                let v = if floor {
                    Ink::Floored([r, g, b, a]).sample(0, 0)
                } else {
                    ink.sample(0, 0)
                };
                if !floor && alpha == 1. {
                    assert_eq!(v, crate::gpu_blur::premul_color(c));
                }
                println!(
                    "ink {rgba} {} {floor} {}",
                    alpha.to_bits(),
                    hex(&v.into_iter().flat_map(f32::to_le_bytes).collect::<Vec<_>>())
                );
            }
        }
    }
}
