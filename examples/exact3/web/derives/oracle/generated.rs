// Every comparison includes its seed position. No result comes from K.
fn generated() {
    let limit = u32::MAX as usize;
    assert_eq!(retry::larger(0), Some(1));
    assert_eq!(retry::larger(limit/2), Some(limit - 1));
    assert_eq!(retry::larger(limit/2+1), Some(limit));
    assert_eq!(retry::larger(limit), None);
    let mut state = 0x4168_7071u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let mut dst = vec![0; 16384];
    let mut plan = Plan {
        facts: Facts {
            covered_regions: Cell::new(false),
            flat_view: Cell::new(false),
            development: false,
        },
        flags: 0,
        resource_pages: vec![()],
        reached: (0..13).collect(),
        selected: vec![0, 2, 12],
    };
    let parts = [
        "",
        "é",
        "\n",
        "\r\n",
        "\0",
        "\u{b}",
        "nav",
        "?.[42]",
        "𝄞",
        "cc-10",
        "Off",
        "PASSWORD",
        "one-time-code",
        "CURRENT-password",
        "function cacheRefuse(){",
        "node._row=row;",
        "/*turn.validate*/prepared=view();",
        "/*turn.validate*/prepared=view()?",
    ];
    let mut bad = 0;
    let mut refused = 0;
    let mut trials = 0;
    for i in 0..1_000_000 {
        let draw = next();
        let mut text = String::new();
        for _ in 0..(draw % 6) {
            text.push_str(parts[next() as usize % parts.len()]);
        }
        if i % 37 == 0 {
            text = "nav".into()
        }
        if i % 10007 == 0 {
            text = "a".repeat(4096)
        }
        let mut bytes = text.into_bytes();
        if i % 7 == 0 {
            bytes.push((i % 256) as u8)
        }
        let ops = [
            if draw & 16 != 0 { 33 } else { 12 },
            16,
            12,
            next(),
            6,
            next(),
        ];
        let mut rows = [u32::MAX; 10];
        let mut marked = [0];
        let mut issue = [u32::MAX];
        let auto = (draw & 1) as u8;
        let sense = (draw >> 1 & 1) as u8;
        let batch = web_derives_first_sensitive(
            &[5],
            &[0, auto as u32, 0, bytes.len() as u32],
            &bytes,
            1 - sense,
            &mut marked,
        )
        .unwrap();
        let single = web_derives_field(&bytes, auto, sense).unwrap();
        let len = web_derives_project(&bytes, &ops, &mut dst).unwrap();
        let mut packed = bytes.clone();
        let mut spans = vec![0, bytes.len() as u32];
        for j in 0..(draw % 8) {
            let piece = parts[draw.rotate_left(4 * j) as usize % parts.len()];
            spans.extend([packed.len() as u32, piece.len() as u32]);
            packed.extend_from_slice(piece.as_bytes());
        }
        spans.extend([0, 0, 0, bytes.len() as u32]);
        let unique = web_derives_inputs(&packed, &spans, &mut rows).unwrap();
        trials += 1;
        let Ok(text) = std::str::from_utf8(&bytes) else {
            bad += 1;
            assert_eq!(web_derives_field_part(&bytes, auto, sense, 1, &mut [0;22]).unwrap(), -2, "{i} {bytes:?}");
            assert_eq!(
                (batch, single, len, unique),
                (-2, -2, -2, -2),
                "{i} {bytes:?}"
            );
            assert_eq!(
                web_leaf_updates_emit(1, 0, &bytes, &[], &mut issue, &mut dst).unwrap(),
                -2,
                "{i} {bytes:?}"
            );
            continue;
        };
        let expected = if auto == 1 {
            autofill(text, sense == 1)
        } else {
            text.eq_ignore_ascii_case("password")
        };
        assert_eq!(
            (batch, single, marked[0]),
            ((!expected) as i64, expected as i32, expected as u8),
            "{i} {text:?}"
        );
        assert_eq!(field_parts(text, auto, sense, 4 + i % 23), expected, "{i} {text:?}");
        let projected = validators::projection(text, &ops);
        assert_eq!(len, projected.len() as i64, "{i} {text:?} {ops:?}");
        assert_eq!(
            &dst[..len as usize],
            projected.as_bytes(),
            "{i} {text:?} {ops:?}"
        );
        let pieces = spans
            .chunks_exact(2)
            .map(|row| {
                let at = row[0] as usize;
                std::str::from_utf8(&packed[at..at + row[1] as usize]).unwrap()
            })
            .collect::<Vec<_>>();
        let sorted = pieces
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(unique, sorted.len() as i64, "{i} {pieces:?}");
        for (index, expected) in sorted.iter().enumerate() {
            assert_eq!(
                pieces.get(rows[index] as usize),
                Some(expected),
                "{i} {pieces:?}"
            );
        }
        assert_eq!(
            web_derives_inputs(&packed, &spans, &mut rows[..sorted.len() - 1]).unwrap(),
            -1,
            "{i} {pieces:?}"
        );

        // A lowered non-string or a failed finite walk counts only for
        // applicable properties in the conservative (non-credential) mode.
        let kind = ((draw >> 8) & 7) as u8;
        let prop = 2 + (draw >> 11 & 1);
        let mut mask = [255; 2];
        let nonstring = sense != 0 && kind & 3 != 0 && (kind & 3 != 2 || prop == 3);
        let first = web_derives_first_sensitive(
            &[kind, 5],
            &[1, auto as u32, 0, bytes.len() as u32, 0, prop, 0, 0],
            &bytes,
            1 - sense,
            &mut mask,
        )
        .unwrap();
        assert_eq!(
            (first, mask),
            (
                if nonstring {
                    0
                } else if expected {
                    1
                } else {
                    2
                },
                [nonstring as u8, expected as u8]
            ),
            "trial {i} kind {kind} prop {prop} sensitivity {sense} value {text:?}"
        );
        plan.flags = draw & 63;
        plan.facts.flat_view.set(plan.flags & 1 != 0);
        plan.facts.development = plan.flags & 4 != 0;
        plan.facts.covered_regions.set(plan.flags & 32 != 0);
        let mode = match i % 1000 {
            0 => 3,
            1 => 4,
            _ => 1 + ((draw >> 6) & 1),
        };
        let mut src = text.to_owned();
        if mode == 3 && draw & 128 != 0 {
            src += bindings::cache_declarations(&plan)
        }
        if mode == 4 && draw & 128 != 0 {
            src += include_str!("leaf-updates.js")
        }
        if mode == 1 && draw & 128 != 0 {
            src += "/*turn.validate*/prepared=view();"
        }
        let rust = leaf::generated(&plan, mode, &src);
        if i % 997 < 5 {
            assert_eq!(retry::emit(mode,plan.flags,&src,&plan.selected), rust, "{i} {mode} {src:?}");
        }
        let got = web_leaf_updates_emit(
            mode,
            plan.flags,
            src.as_bytes(),
            &plan.selected,
            &mut issue,
            &mut dst,
        )
        .unwrap();
        let (n, reference) = match rust {
            Ok(value) => (got, value),
            Err(msg) => {
                refused += 1;
                assert_eq!(got, -3, "{i} {mode} {src:?}");
                (web_derives_hook_error(issue[0], &mut dst).unwrap(), msg)
            }
        };
        assert_eq!(n, reference.len() as i64, "{i} {mode} {src:?}");
        assert_eq!(
            &dst[..n as usize],
            reference.as_bytes(),
            "{i} {mode} {src:?}"
        );
    }
    println!("{trials} {bad} {refused}");
}
