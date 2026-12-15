fn emit(s: Vec<u8>, m: LeafMetrics) {
    emit_metrics("measure", s, m);
}
fn emit_metrics(kind: &str, s: Vec<u8>, m: LeafMetrics) {
    assert!(m.has_natural_size);
    let mut d: Vec<u8> = [
        m.size[0],
        m.size[1],
        m.contributions[0].min_content,
        m.contributions[0].max_content,
        m.contributions[1].min_content,
        m.contributions[1].max_content,
    ]
    .into_iter()
    .flat_map(|x| x.raw().to_le_bytes())
    .collect();
    d.extend((m.baseline.is_some() as u32).to_le_bytes());
    d.extend(m.baseline.map_or(0, LayoutUnit::raw).to_le_bytes());
    d.extend((m.ratio.is_some() as u32).to_le_bytes());
    d.extend(m.ratio.unwrap_or_default().to_le_bytes());
    crate::vector(kind, &s, &d)
}

pub fn generated_measure(width: f32, height: f32, flags: u32) {
    let known = [
        (flags & 1 != 0).then_some(LayoutUnit::from_raw(flags as i32)),
        (flags & 2 != 0).then_some(LayoutUnit::from_raw(-(flags as i32))),
    ];
    let has_ratio = flags & 4 != 0;
    let leaf = FixedLeaf {
        width,
        height,
        has_ratio,
    };
    emit(
        crate::measure_loan::pack(known, width, height, has_ratio, None),
        leaf.measure(known).unwrap(),
    );
}
pub fn probe_measure() {
    use crate::measure_loan::pack;
    for known in [
        [None, None],
        [Some(px(47.25)), None],
        [None, Some(px(8.))],
        [Some(px(0.)), Some(px(100.))],
    ] {
        for (width, height) in [
            (0., 1.),
            (1., 0.),
            (1., 2.),
            (35.0078125, -0.0078125),
            (f32::NAN, f32::INFINITY),
            (f32::MAX, -f32::MAX),
            (300., 150.),
            (1., f32::MIN_POSITIVE),
        ] {
            for has_ratio in [true, false] {
                let leaf = FixedLeaf {
                    width,
                    height,
                    has_ratio,
                };
                emit(
                    pack(known, width, height, has_ratio, None),
                    leaf.measure(known).unwrap(),
                );
            }
        }
        for text in ["", "two words", "a b c d 123\nmore", "λ世"] {
            let leaf = TextLeaf {
                text: text.into(),
                paragraph: Paragraph::from_style(&StyleProps::default()),
            };
            let mono = Monospace::default();
            let runs = [TextRun::new(text, leaf.paragraph.strut)];
            let min = mono.measure(&runs, &leaf.paragraph, AxisOffer::MinContent);
            let max = mono.measure(&runs, &leaf.paragraph, AxisOffer::MaxContent);
            let m = mono.measure(
                &runs,
                &leaf.paragraph,
                known[0].map_or(AxisOffer::MaxContent, |w| AxisOffer::Definite(from_unit(w))),
            );
            emit(
                pack(
                    known,
                    m.width,
                    m.height,
                    false,
                    Some((
                        [min.width, min.height, max.width, max.height],
                        m.first_baseline,
                    )),
                ),
                leaf.measure(known).unwrap(),
            );
        }
    }
}
