fn read_long(d: &[u32], at: usize) -> i64 {
    i64::from(d[at]) | (i64::from(d[at + 1]) << 32)
}
fn call_line(op: u32, d: &[u32]) -> [u32; 33] {
    let mut q = [0; 33];
    flex_k::fx_layout_line(op, d, &mut q).unwrap();
    q
}
fn decode_line(q: &[u32]) -> Line {
    Line {
        start: q[0] as usize,
        end: q[1] as usize,
        hypothetical: LayoutSum::from_raw(read_long(q, 2)),
        extras: read_long(q, 4),
        bases: Bases {
            growing_total: read_long(q, 6),
            grows: f64::from_bits(read_long(q, 8) as u64),
            shrink: (q[12] != 0).then_some(NodeKey {
                index: q[10],
                generation: q[11],
            }),
        },
        cross: u(q[13]),
        ascent: (q[18] & 1 != 0).then_some(u(q[14])),
        descent: u(q[15]),
        last_ascent: (q[18] & 2 != 0).then_some(u(q[16])),
        last_descent: u(q[17]),
        main_used: read_long(q, 19),
        auto_margins: q[21] as usize,
        has_baseline: q[22] != 0,
    }
}
fn line_phase(tag: u32) -> Phase {
    match tag {
        13 => Phase::Cross,
        17 => Phase::Place,
        _ => unreachable!(),
    }
}
