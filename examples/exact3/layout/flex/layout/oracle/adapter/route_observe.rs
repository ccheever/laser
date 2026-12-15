fn save_route(op: u64, d: [u32; 4], q: [u32; 6]) {
    if !cfg!(target_arch = "wasm32") {
        let mut row = vec![op, 4, 6];
        row.extend(d.iter().chain(&q).map(|&x| x as u64));
        crate::trace::save(&row);
    }
}
#[test]
fn line_storage() {
    let mut lines = SmallLines::default();
    for n in 0..72 {
        let len = lines.len() as u32;
        let empty = lines.is_empty() as u32;
        let last = lines.last().map(|l| l.start);
        assert_eq!(lines.last_mut().map(|l| l.start), last);
        for j in 0..=n {
            let d = [
                lines.first.is_some() as u32,
                lines.rest.len() as u32,
                j as u32,
                0,
            ];
            let mut r = [len, empty, 0, 0, 0, 0];
            if let Some(idx) = last {
                if lines.first.as_ref().is_some_and(|l| l.start == idx) {
                    r[4] = 1;
                } else {
                    r[4] = 2;
                    r[5] = lines.rest.iter().position(|l| l.start == idx).unwrap() as u32;
                }
            }
            if j == n {
                lines.push(Line {
                    start: j,
                    ..Default::default()
                });
            }
            assert_eq!(lines[j].start, j);
            lines[j].end = j + 1;
            if lines.first.as_ref().is_some_and(|l| l.end == j + 1) {
                r[2] = 1;
            } else {
                r[2] = 2;
                r[3] = lines.rest.iter().position(|l| l.end == j + 1).unwrap() as u32;
            }
            save_route(64, d, r);
        }
    }
}
fn record_route(p: &Phase, resume: bool, hot: bool) {
    let tag = phase_tag(p);
    let mut q = [tag, 1, 0, 0, 0, 0];
    if !hot {
        q = [24, 0, 0, 0, 0, 0];
    }
    if matches!(p, Phase::Finish) && resume {
        q = [25, 0, 0, 0, 0, 0];
    }
    if let Phase::CrossAnswer(measure) = p {
        q[2] = (!*measure) as u32;
    }
    save_route(
        65,
        [
            tag,
            resume as u32,
            matches!(p, Phase::CrossAnswer(true)) as u32,
            0,
        ],
        q,
    );
}
