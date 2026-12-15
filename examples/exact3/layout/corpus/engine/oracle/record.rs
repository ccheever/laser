fn project(
    emitted: &[Emitted],
    inline: &[bool],
    text: Vec<Option<Vec<[i32; 4]>>>,
    glyphless: &[bool],
    columns: bool,
) -> Result<Reading, String> {
    let (e, m, t) = lc_pack(emitted, inline, &text, glyphless);
    let result = stock_project(emitted, inline, text, glyphless, columns);
    let (n, out) = match &result {
        Ok(Reading::Frames(v)) => {
            let words = tape(v);
            (words.len() as i32, words)
        }
        Ok(Reading::Fragments { node, count }) => (-5, vec![*node as i32, *count as i32]),
        Err(s) => {
            let args = s
                .split(|c: char| !c.is_ascii_digit())
                .filter_map(|v| v.parse::<i32>().ok())
                .collect::<Vec<_>>();
            assert_eq!(args.len(), 2);
            (
                if s.contains("names box") {
                    -3
                } else if s.contains("two pieces") {
                    -4
                } else {
                    assert!(s.contains("no piece"));
                    -6
                },
                args,
            )
        }
        _ => unreachable!(),
    };
    println!(
        "{}",
        serde_json::json!(["project", e, m, t, columns, n, out])
    );
    result
}
pub fn lc_record() {
    tests::lc_all();
    let sample = Emitted {
        index: 0,
        piece: 1,
        origin: [128, -64],
        size: [225, 90],
        border: [6, 7, 8, 9],
        padding: [1, 2, 3, 4],
        overflow: [-24, -13, 256, 130],
        content: Some([2, 8, 223, 85]),
        leftward: true,
        upward: false,
        scroll: None,
    };
    for w in [0, 100] {
        for cols in [true, false] {
            for inl in [true, false] {
                let a = Emitted {
                    size: [w, 80],
                    ..sample.clone()
                };
                let b = Emitted {
                    piece: 0,
                    origin: [79, 200],
                    size: [w, 66],
                    ..sample.clone()
                };
                for v in [
                    vec![],
                    vec![a.clone()],
                    vec![a.clone(), b.clone()],
                    vec![a.clone(), a.clone()],
                    vec![b, Emitted { piece: 2, ..a }],
                ] {
                    let _ = project(&v, &[inl], vec![Some(vec![])], &[true], cols);
                }
            }
        }
    }
    for x in [
        -100, -97, -96, -65, -33, -32, -31, 0, 31, 32, 33, 6431, 6432, 6433,
    ] {
        println!("{}", serde_json::json!(["px", x, browser_pixels(x)]));
    }
    for (rev, a, b, low, hi, c) in [
        (false, 0, 64, 0, 4672, Some((0, 4608))),
        (false, 0, 64, 0, 4672, Some((0, 100))),
        (false, 0, 64, 0, 4672, Some((0, 4672))),
        (true, 64, 0, -640, 4672, None),
        (true, 64, 0, 0, 4672, Some((0, 4672))),
        (true, 64, 0, 0, 4672, Some((64, 4672))),
    ] {
        println!(
            "{}",
            serde_json::json!([
                "axis",
                rev,
                a,
                b,
                low,
                hi,
                c,
                axis_extent(rev, 4672, [a, b], [low, hi], c)
            ])
        );
    }
    for display in [Display::Block, Display::Flex, Display::InlineFlex] {
        for dir in [
            FlexDirection::Row,
            FlexDirection::RowReverse,
            FlexDirection::Column,
            FlexDirection::ColumnReverse,
        ] {
            for wrap in [FlexWrap::WrapReverse, FlexWrap::Wrap] {
                for over in [Overflow::Hidden, Overflow::Visible] {
                    let mut s = BoxStyle::default();
                    s.display = display;
                    s.flex_direction = dir;
                    s.flex_wrap = wrap;
                    s.writing.direction = Direction::Rtl;
                    s.overflow = [over, Overflow::Clip];
                    let (x, y) = overflow_directions(&s);
                    println!(
                        "{}",
                        serde_json::json!([
                            "dir",
                            display as u32,
                            dir as u32,
                            wrap as u32,
                            over as u32,
                            x as u32 + 2 * y as u32
                        ])
                    );
                }
            }
        }
    }
}
