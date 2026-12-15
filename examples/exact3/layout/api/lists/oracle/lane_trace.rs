use exact_layout::*;

pub fn lanes() {
    let mut trace = vec![];
    let mut a = LaneItemList::with_capacity(65);
    let mut b = LaneItemList::default();
    let mut seed = 0x5341f677u32;
    let mut ops = (0..135).map(|i| (0, i)).collect::<Vec<_>>();
    ops.extend([
        (1, 0),
        (2, 0),
        (2, 63),
        (2, 64),
        (2, 134),
        (2, 192),
        (3, 135),
        (3, 129),
        (3, 128),
        (3, 63),
        (0, 63),
        (0, 64),
        (3, 0),
        (0, 0),
    ]);
    ops.extend((0..=135).map(|i| (4, i)));
    for (op, i) in ops {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let item = LaneItemRecord {
            start_lane: seed as u16,
            span: (seed >> 16) as u16,
            stack_start: seed as i32,
            outer_stack: !seed as i32,
        };
        match op {
            0 => a.push(item),
            1 => b = a.clone(),
            2 => a.set(i, item),
            3 => a.truncate(i),
            _ => {}
        }
        let list = if op == 4 { &b } else { &a };
        let j = if op == 3 { i.saturating_sub(1) } else { i };
        let got = list.get(j);
        let v = got.unwrap_or_default();
        trace.extend([
            op,
            i as u32,
            seed,
            list.len() as u32,
            list.is_empty() as u32,
            j as u32,
            got.is_some() as u32,
            v.start_lane.into(),
            v.span.into(),
            v.stack_start as u32,
            v.outer_stack as u32,
        ]);
    }
    std::fs::write(
        "lanes",
        trace
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
}
