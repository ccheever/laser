mod lc {
    include!(concat!(env!("LC_LIB"), "/ledger.rs"));
}
fn main() {
    use ranges::Set;
    use std::collections::BTreeSet;
    assert_eq!(
        adapter::shape(&document::Node::default(), 0, None),
        "()",
        "shape bypass"
    );
    assert_eq!(
        lc::lc_main_run(1, b"check", b"", true, &mut [], &mut []).unwrap(),
        -1
    );
    let limit = u32::MAX as usize;
    for scale in [1, 2, 4, 6, 8, 12, 16, 64] {
        let n = limit / scale;
        assert_eq!(adapter::capacity(0, scale, n), n * scale);
        assert_eq!(adapter::capacity(1, scale, n.saturating_add(1)), limit);
        assert_eq!(adapter::capacity(1, scale, usize::MAX), limit);
    }
    assert_eq!(adapter::grow(1 << 31), limit);
    let mut shape_edges = 0;
    for (doc, diff) in audit_shapes() {
        let expected = shape::key(&doc, diff);
        assert_eq!(adapter::shape(&doc, 2, Some(diff)), expected, "{diff:?}");
        shape_edges += 1;
    }
    let mut checked_scalars = 0;
    for start in (0..0x110000).step_by(512) {
        let s: String = (start..start + 512).filter_map(char::from_u32).collect();
        checked_scalars += s.chars().count();
        let reading = engine::Reading::Refused(s.clone());
        assert_eq!(
            adapter::rejected(3, &s),
            format!("the engine now reads {reading:?}"),
            "Unicode block {start}"
        );
    }
    let mut x = 0xfa6a2bcc0b306238u64;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x as usize
    };
    let mut trees = 0;
    let mut candidates = 0;
    let mut verdicts = 0;
    for seed in 0..19000 {
        trees += 1;
        let n = generate::generate(seed);
        let mut frame = geometry::Frame::new([seed as i32, -1, 2, 3], [4, 5], None);
        let edge = [i32::MIN, seed as i32, i32::MAX, -1];
        if seed & 1 != 0 {
            frame.pieces = Some(vec![]);
        }
        if seed & 2 != 0 {
            frame.pieces = Some(vec![frame.rect, edge]);
        }
        if seed & 4 != 0 {
            frame.text = Some(vec![edge]);
        }
        if seed & 8 != 0 {
            frame.fragments = Some(vec![edge, frame.rect]);
        }
        if seed & 16 != 0 {
            frame.port = Some(edge);
        }
        let frames = vec![None, Some(frame)];
        assert_eq!(
            adapter::frame_text(&frames),
            captures::render_frames(&frames).replace('\t', " ")
        );
        assert_eq!(ledger::strata(&n), adapter::strata(&n), "strata {seed}");
        let a = ledger::shape(&n, true);
        let b = ledger::shape(&n, false);
        let name = seed.to_string();
        let pos = seed as u32;
        let begin = pos + name.len() as u32;
        let mid = begin + a.len() as u32;
        let end = mid + b.len() as u32;
        let why = if seed % 2 == 0 { "λ" } else { "" };
        let outcome = ledger::Outcome::Refused(why.into());
        let bits = ledger::strata(&n)
            .into_iter()
            .enumerate()
            .fold(0, |mask, (i, x)| mask | ((x as u32) << i));
        assert_eq!(
            adapter::observe(&n, &name, Some(&outcome), pos),
            (
                [3, 0, bits, pos, begin, mid, end, end + why.len() as u32],
                format!("{name}{a}{b}{why}").into_bytes()
            )
        );
        if seed % 47 == 0 {
            candidates += 1;
            reduce::candidates_against(n.clone(), seed as usize);
        }
        for kinds in [false, true] {
            assert_eq!(
                ledger::shape(&n, kinds),
                adapter::shape(&n, kinds as u32, None),
                "shape {seed}"
            )
        }
        let d = geometry::Difference {
            node: next() % n.count(),
            edge: ["width", "box", "fragments", "height", "x"][next() % 5],
            expected: (next() % 4 != 0).then(|| next() as i32),
            actual: (next() % 4 != 0).then(|| next() as i32),
        };
        let mut tree = n.clone();
        let mut start = seed as usize + 123;
        reduce::assign(&mut tree, &mut start);
        assert_eq!(
            adapter::target(&tree, d),
            reduce::target_words(tree, d),
            "witness {seed}"
        );
        assert_eq!(
            shape::key(&n, d),
            adapter::shape(&n, 2, Some(d)),
            "key {seed}"
        );
    }
    let mut counts = [0; 10];
    for i in 0..1000000 {
        let pid = i as u32;
        assert_eq!(adapter::io_message(0, pid, "", ""), format!("tmp-{pid}"));
        let mut a = String::new();
        for _ in 0..next() % 12 {
            a.push_str(
                [
                    "\r", "\n", "\r\n", "\0", "x", "€", "\t", "𝄞", "λ", "\u{2028}", " ", "123",
                ][next() % 12],
            );
        }
        let lines = match i % 4 {
            0 => format!("#seed {i}\r\n{a}\n#last"),
            1 => format!(" #keep\n{a}\r"),
            2 => format!("#ignored\n#{a}\n\n"),
            _ => a.clone(),
        };
        let mut offset = 0;
        for reference in lines.lines().filter(|line| !line.starts_with('#')) {
            let [start, end, next_row] = adapter::line(&lines, offset).unwrap();
            assert_eq!(reference, &lines[start..end]);
            offset = next_row;
        }
        assert!(adapter::line(&lines, offset).is_none());
        let field = if i % 2 == 0 {
            format!("+{}", (i as u64).wrapping_mul(0x9e3779b97f4a7c15))
        } else {
            a.clone()
        };
        assert_eq!(
            adapter::seed_number(&field),
            field.parse::<u64>().map_err(|_| "bad seed".to_owned())
        );
        let b = match next() % 6 {
            0 => a.clone(),
            1 => format!("{a}\n"),
            2 => a.replace('\r', ""),
            3 => a.chars().rev().collect(),
            4 => format!("\n{a}\n\n"),
            _ => String::new(),
        };
        let delta = ledger::observed(&a, &b);
        assert_eq!(adapter::difference(&a, &b), delta, "line {i}");
        counts[delta.is_some() as usize] += 1;
        let row = format!(
            "{}{}{}",
            a,
            "\t".repeat(if i % 2 == 0 { 7 } else { next() % 12 }),
            b
        );
        let value = representatives::fields(&row);
        assert_eq!(adapter::fields(&row), value, "row {i}");
        counts[2 + value.is_ok() as usize] += 1;
        let mut args = vec![
            [
                "capture",
                "recapture",
                "check",
                "case",
                "reduce",
                "cluster",
                "refresh-ledger",
                &a,
            ][next() % 8]
                .to_owned(),
        ];
        if i % 3 != 0 {
            args.push(match next() % 8 {
                0 => format!("+{}", next()),
                1 => format!("{}", next()),
                2 => "18446744073709551616".into(),
                3 => "legacy".into(),
                4 => "columns".into(),
                5 => "inline".into(),
                _ => a.clone(),
            });
        }
        if i % 13 == 0 {
            args.clear()
        } else if i % 17 == 0 {
            args.extend([a.clone(), b.clone()]);
        }
        let unwind = i % 4 != 0;
        let command = plan(&args, unwind);
        assert_eq!(adapter::plan(&args, unwind), command, "plan {i} {args:?}");
        counts[4 + command.is_ok() as usize] += 1;
        let set = Set::BOTH[i % 2];
        let corpus = ranges::CORPORA[1 + next() % 13];
        let start = corpus.seeds(set).start;
        let seed = start + (next() % 500) as u64;
        let field = match next() % 7 {
            0 => a.clone(),
            1 => format!("{}", start + 500),
            2 => format!("+{seed:09}"),
            3 => "18446744073709551616".to_owned(),
            _ => seed.to_string(),
        };
        let rows = if set == Set::Development {
            let tag = if next() % 4 == 0 {
                "differs"
            } else {
                "matched"
            };
            format!(
                "head\n# seed\tfamily\toutcome\tfirst difference or diagnostic\n{field}\tx\t{tag}\r\n{seed}\tz\tmatched\tdetail"
            )
        } else {
            let tail = match next() % 5 {
                0 => format!("\n{seed}\t{seed}"),
                1 => format!("\n{a}"),
                2 => "\t".to_owned(),
                _ => String::new(),
            };
            format!("head\n# matched seeds (first and last of each run)\n{field}\t{seed}{tail}")
        };
        let rows = if next() % 15 == 0 { a.clone() } else { rows };
        let orig =
            ledger::matched(corpus, set, &rows).map(|ids| ids.into_iter().collect::<Vec<_>>());
        assert_eq!(
            adapter::matched(corpus, set, &rows),
            orig,
            "matched {i} {rows:?}"
        );
        counts[8 + orig.is_ok() as usize] += 1;
        reduce::text_changes(a.clone());
        let mut bytes = a.into_bytes();
        bytes.push(i as u8);
        let valid = std::str::from_utf8(&bytes).is_ok();
        counts[6 + valid as usize] += 1;
        if !valid {
            assert_eq!(
                lc::lc_ledger_matched_seeds(1, 0, &bytes, &mut [0; 500], &mut [0; 2]).unwrap(),
                -2
            );
            assert_eq!(
                lc::lc_main_run(1, &bytes, &[], true, &mut [0], &mut []).unwrap(),
                -2
            );
            assert_eq!(lc::lc_ledger_difference(&bytes, &[], &mut []).unwrap(), -2);
            assert_eq!(
                lc::lc_representatives_fields(&bytes, &mut [0; 16], &mut []).unwrap(),
                -2
            );
        }
        if i < 65536 {
            verdicts += 1;
            let mut seeds =
                || -> BTreeSet<_> { (0..next() % 25).map(|_| (next() % 40) as u64).collect() };
            let a = seeds();
            let b = seeds();
            assert_eq!(ledger::runs(&a), adapter::runs(&a));
            let set = Set::BOTH[i % 2];
            let r = i % 3 == 0;
            assert_eq!(
                ledger::floor(set, &a, &b, r),
                adapter::check_floor(
                    set,
                    &a.iter().copied().collect::<Vec<_>>(),
                    &b.iter().copied().collect::<Vec<_>>(),
                    r
                )
                .err()
                .unwrap_or_default()
            );
            let e = format!("{i}");
            let f = if next() % 2 == 0 { "a" } else { &e };
            let val = [None, Some("d"), Some("y")][next() % 3];
            assert_eq!(
                representatives::verdict(&e, f, "d", val.map(str::to_owned), "a", f),
                adapter::verdict(&e, f, "d", val, "a", f)
            );
        }
    }
    assert!(counts.iter().all(|&n| n > 0));
    let iterations = counts[0] + counts[1];
    let grammar_counts = grammar(1000000);
    for pair in counts
        .chunks_exact(2)
        .chain(grammar_counts.iter().map(|p| p.as_slice()))
    {
        assert_eq!(pair.iter().sum::<usize>(), iterations);
    }
    println!(
        "{}",
        serde_json::json!({
            "shape_edges":shape_edges, "debug_scalars":checked_scalars,
            "temporary_paths":iterations, "cluster_rows":reduce::outputs(),
            "declarations": ranges::CORPORA.iter().copied().map(representatives::compare_table).collect::<Vec<_>>(),
            "html_cluster_rejected_accepted":grammar_counts,
            "trees":trees, "observations":trees, "witness_contexts":trees, "compact_frames":trees,
            "row_scans_and_seeds":iterations, "candidate_sets":candidates, "text_edits":iterations,
            "runs_floors_verdicts":verdicts, "unchanged_changed":counts[..2],
            "bad_good_fields":counts[2..4], "bad_good_cli":counts[4..6],
            "invalid_valid_utf8":counts[6..8], "floor_invalid_valid":counts[8..]
        })
    );
}
