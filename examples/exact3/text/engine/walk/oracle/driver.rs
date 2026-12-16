fn words(r: LineRange) -> [u32; 11] {
    [
        u32::try_from(r.cells.0).unwrap(), u32::try_from(r.cells.1).unwrap(), u32::try_from(r.bytes.0).unwrap(), u32::try_from(r.bytes.1).unwrap(),
        u32::try_from(r.source.0).unwrap(), u32::try_from(r.source.1).unwrap(), r.used.raw() as u32, r.height.raw() as u32,
        r.baseline.raw() as u32, r.forced as u32, u32::try_from(r.next.cell).unwrap(),
    ]
}
let mut seed = 0x53454edu32;
let cases = [
    ("", 10., 100, 0), ("abc", 10., 0, 0), ("abc", 10., 70, 1),
    ("a b c", 9.125, 17, 2), ("a b c", 9.013, 20, 2),
    ("a b c", 10., 40, 3), ("extra\u{ad}ordinary example", 10., 75, 2),
    ("a\tb\nc", 9., 12, 2), ("אx yz", 8., 8, 2),
    ("😀家abc", 9.02, 28, 2), ("a  b c d", 7.43, 25, 3),
    ("a\u{ad}bb", 12., 8, 1), ("a\u{ad}bb", 12., 8, 0),
    ("a b c", 9., 10, 0), ("a b c", 10., 10, 1),
    ("aa bb cc", 9., 30, 2), ("abcde", 9.013, 20, 2),
    ("x", 10., 10, 1), ("aa bb", 9.31, 17, 2),
    ("a\nb", 8.08, 100, 2), ("  ", 10., 0, 2),
];
for (n, (text, em, width, mode)) in cases.into_iter().enumerate() {
    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    let mut sh = DeterministicShaper { em };
    let style = TextStyle {
        white_space: if text.contains('\n') { WhiteSpace::PreWrap } else { WhiteSpace::Normal },
        overflow_wrap: if matches!(n, 9 | 16 | 18) { OverflowWrap::Anywhere } else { OverflowWrap::Normal },
        ..Default::default()
    };
    let mut p = Prepared::new(&Items::plain(text), &[style], Settings::default(), &mut sh).unwrap();
    if n == 18 {
        let core = std::rc::Rc::make_mut(&mut p.core);
        core.soft_breaks_prefix_exact = false;
        core.runs[0].clear_safety();
    }
    let offer = LineOffer {
        width: LayoutUnit::from_raw(width * 64),
        indent: LayoutUnit::from_raw(if n % 3 == 1 { (seed % 900) as i32 } else { 0 }),
        filter: match n {
            9 => BreakFilter::MinContent,
            15 => BreakFilter::MaxContent,
            _ => BreakFilter::Layout,
        },
    };
    let with = mode == 0 || (mode >= 2 && n % 2 == 0);
    let mut cursor = LineCursor { cell: match n { 13 | 14 => 2, 17 => usize::MAX, _ => 0 } };
    let mut row = vec![
        mode, with as u32, u32::try_from(cursor.cell).unwrap_or(u32::MAX), offer.width.raw() as u32, offer.indent.raw() as u32,
        offer.filter as u32, u32::try_from(p.flow.cells.len()).unwrap(), u32::try_from(p.flow.text.len()).unwrap(),
        u32::try_from(p.breaks.len()).unwrap(), u32::try_from(p.runs.len()).unwrap(), u32::try_from(p.metrics.len()).unwrap(), u32::try_from(p.tabs().len()).unwrap(),
        u32::try_from(p.edge_prefix().len()).unwrap(), u32::try_from(p.spaced_hyphens().len()).unwrap(), p.flow.has_place as u32,
        u32::try_from(p.itemization.boxes.len()).unwrap(), p.plain_prefix_header as u32, p.soft_breaks_prefix_exact as u32,
    ];
    let mut output = vec![];
    let mut add = |l| output.extend(words(l));
    let (estimated, metrics) = match mode {
        0 | 1 => {
            let one = if mode == 0 {
                p.next_line_exact(&mut cursor, offer, &mut sh).map(WalkOutcome::Exact)
            } else {
                p.next_line_fast(&mut cursor, offer)
            };
            if let Some(o) = one {
                let l = o.into_inner();
                assert_eq!(cursor, l.next);
                add(l);
                (!o.is_exact(), TextBlockMetrics { line_count: 1, height: l.height,
                    max_line_width: l.used.max(LayoutUnit::ZERO) })
            } else {
                (false, TextBlockMetrics::default())
            }
        }
        _ => {
            let provider = with.then_some(&mut sh as &mut dyn Shaper);
            let o = if mode == 2 {
                p.walk_line_ranges(offer, provider, &mut add)
            } else {
                p.measure_block(offer, provider)
            };
            (!o.is_exact(), o.into_inner())
        }
    };
    row.extend([estimated as u32, u32::try_from(metrics.line_count).unwrap(), metrics.height.raw() as u32,
                metrics.max_line_width.raw() as u32, u32::try_from(output.len()).unwrap()]);
    row.extend(output);
    row.extend(te_walk_tape(n));
    emit(&row);
}
