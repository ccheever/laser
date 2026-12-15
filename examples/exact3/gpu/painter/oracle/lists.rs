fn packed(words: &[u32]) -> String {
    hex(&words
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .collect::<Vec<_>>())
}

pub fn list_cases() {
    for rows in [64, 1024] {
        let v = crate::steps::law(rows);
        println!(
            "steps {rows} {}",
            packed(&[
                v.turns,
                v.submissions,
                v.pending,
                v.trim_turns,
                v.trim_submissions
            ])
        );
    }
    let style = StrokeStyle::default();
    println!(
        "style {}",
        packed(&[
            style.width.to_bits(),
            style.cap as u32,
            style.join as u32,
            style.miter_limit.to_bits()
        ])
    );
    for i in 0..18 {
        println!(
            "entry {i} {}",
            hex(crate::destination::ENTRIES[i].as_bytes())
        );
    }
    let color = Color {
        r: 9,
        g: 7,
        b: 55,
        a: 121,
    };
    let mut list = PaintList::default();
    list.save();
    list.clip(
        Path::rect(1., 2., 3., 4.),
        FillRule::EvenOdd,
        Transform::identity(),
    );
    list.blur_rect(3, 4, 50, 5, 0.5, Some(color));
    list.glyph_doc([2., 3.], ExglDoc::default(), color);
    list.restore();
    let mut records = vec![0, 0];
    for cmd in &list.0 {
        let (tag, v) = match cmd {
            PainterCommand::Save => (0, vec![]),
            PainterCommand::Restore => (1, vec![]),
            PainterCommand::Clip {
                path,
                rule,
                transform,
            } => {
                let mut v = vec![*rule as u32];
                v.extend(crate::pack::path_words(path, *transform));
                (3, v)
            }
            PainterCommand::BlurRect {
                x,
                y,
                width,
                height,
                sigma,
                tint,
            } => {
                let c = tint.unwrap();
                (
                    8,
                    vec![
                        *x,
                        *y,
                        *width,
                        *height,
                        sigma.to_bits(),
                        1,
                        u32::from_be_bytes([c.r, c.g, c.b, c.a]),
                    ],
                )
            }
            PainterCommand::GlyphRuns {
                origin,
                doc,
                default_color: c,
            } => {
                let mut v = origin.map(f32::to_bits).to_vec();
                v.push(u32::from_be_bytes([c.r, c.g, c.b, c.a]));
                v.extend(crate::document::words(doc));
                (7, v)
            }
            _ => unreachable!(),
        };
        records.extend([tag, v.len() as u32]);
        records.extend(v);
        records[1] += 1;
        records[0] = records.len() as u32;
        println!("list {}", packed(&records));
    }
    for &op in crate::OPS {
        for fractional in [false, true] {
            for alpha in [0u8, 120, 255] {
                let mut list = PaintList::default();
                if fractional {
                    list.clip(
                        Path::rect(0.5, 0.5, 7., 7.),
                        FillRule::NonZero,
                        Transform::identity(),
                    );
                }
                list.0.push(PainterCommand::Draw {
                    path: Arc::new(Path::rect(2., 2., 2., 2.)),
                    rule: FillRule::NonZero,
                    ink: Ink::Floored([0, 0, 0, alpha]),
                    op,
                });
                let job = Replay::new(Handle::new(1, 1), Handle::new(1, 1), 8, 8, &list);
                let route = if job.reads {
                    1
                } else if job.batches.is_empty() {
                    0
                } else if job.batches[0].pipeline == DIMINISH {
                    let b = &job.batches[0];
                    let ink = b.ink.sample(2, 2);
                    println!(
                        "diminish {alpha} {}",
                        packed(&[
                            ink[0].to_bits(),
                            ink[3].to_bits(),
                            b.constant.unwrap()[3].to_bits()
                        ])
                    );
                    16
                } else if job.batches.len() == 2 {
                    if job.batches[0]
                        .spans
                        .as_slice()
                        .iter()
                        .any(|s| s.y == 2 && s.x <= 2 && s.end() > 2)
                    {
                        10
                    } else {
                        12
                    }
                } else {
                    8
                };
                println!("route {} {fractional} {alpha} {route}", op as u32);
            }
        }
    }
    for b in [
        vec![255, 255, 1, 1, 255, 0, 24],
        vec![8, 255, 77],
        vec![255; 9],
    ] {
        let (full, part) = by_coverage(vec![RowSpan {
            x: 0,
            y: 0,
            width: b.len() as u32,
            bytes: b.clone(),
        }]);
        for s in full.into_iter().chain(part) {
            println!("run {} {} {}", hex(&b), s.x, s.end());
        }
    }
    for (tag, sigma, overlay) in [
        (0, 0., true),
        (7, 0., false),
        (8, -1., false),
        (8, 1., false),
        (8, f32::NAN, false),
        (8, -0., false),
    ] {
        let mut list = PaintList::default();
        match tag {
            0 => list.save(),
            7 => list.glyph_doc([0., 0.], ExglDoc::default(), color),
            _ => list.blur_rect(1, 1, 2, 2, sigma, None),
        }
        let job = if overlay {
            Replay::build::<true>(Handle::new(1, 1), Handle::new(1, 1), 8, 8, &list, None)
        } else {
            Replay::new(Handle::new(1, 1), Handle::new(1, 1), 8, 8, &list)
        };
        let code = match job.refused {
            None => 0,
            Some(s) if s.contains("Overlays") => 2,
            Some(s) if s.contains("rasterizer") => 4,
            Some(s) if s.contains("sigma") => 5,
            other => panic!("{other:?}"),
        };
        println!("admit {tag} {overlay} {} {code}", sigma.to_bits());
    }
}
