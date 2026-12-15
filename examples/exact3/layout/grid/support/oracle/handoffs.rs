// Run in the adapter module. All five Rust vectors retain their normal
// allocation policies. The retained fragment list lives in the K owner.
fn pool_loan(input: &[u32], expected: &[u32]) {
    let kind = QuestionKind::Layout(ConstraintSpace::default());
    let mut frame = GridFrame::new(&kind);
    frame.index = 31;
    frame.laid_out_held_from = input[2] as usize;
    frame.row_dependent_columns = true;
    frame.reviewed_columns = true;
    frame.repeat_columns = true;
    frame.repeated_for_intrinsic = true;
    frame.inline_cursor = 73;
    frame.measured_block = false;
    frame.inline_contributions.reserve_exact(input[4] as usize);
    frame.laid_out.reserve_exact(input[5] as usize);
    frame.row_measured.reserve_exact(input[6] as usize);
    frame.out_of_flow.reserve_exact(input[7] as usize);
    frame.positioned.reserve_exact(input[8] as usize);
    let capacities = |f: &GridFrame| {
        [
            f.inline_contributions.capacity(),
            f.laid_out.capacity(),
            f.row_measured.capacity(),
            f.out_of_flow.capacity(),
            f.positioned.capacity(),
        ]
        .map(|x| u32::try_from(x).unwrap())
    };
    assert_eq!(capacities(&frame), input[4..9]);
    assert_eq!(frame.laid_out.len(), input[3] as usize);
    for &bit in &input[10..] {
        frame
            .row_measured
            .push((bit != 0).then(|| crate::RowMeasured {
                id: FragmentId(1),
                space: ConstraintSpace::default(),
                exact_only: false,
                fit_offer: None,
            }));
    }
    for i in 0..input[0] {
        let holds = frame.refs.holds.get_or_insert_with(|| Holds::new(0));
        assert_eq!(holds.call(5, 0, i), 0);
    }
    if input[1] != 0 {
        frame.refs.put_root(FragmentId(0));
    }
    let prepared = prepare_grid_frame_for_pool(&mut frame);
    assert_eq!(prepared as u32, expected[0]);
    assert_eq!(capacities(&frame), expected[1..6]);
    if prepared {
        assert!(frame.row_measured.is_empty());
        assert!(frame.refs.holds.is_none());
        assert!(recycle_grid_frame(&mut frame, &kind));
        assert!(matches!(frame.phase, Phase::Initialize));
        assert_eq!(frame.index, 0);
        assert_eq!(frame.inline_cursor, 0);
        assert_eq!(frame.laid_out_held_from, 0);
        assert!(!frame.row_dependent_columns && !frame.reviewed_columns);
        assert!(!frame.repeat_columns && !frame.repeated_for_intrinsic && frame.measured_block);
    } else {
        assert_eq!(frame.refs.count(), input[0]);
        assert_eq!(frame.refs.pending(), input[1]);
        assert_eq!(frame.index, 31);
        assert_eq!(frame.inline_cursor, 73);
        assert_eq!(
            frame
                .row_measured
                .iter()
                .map(|v| v.is_some() as u32)
                .collect::<Vec<_>>(),
            input[10..]
        );
    }
}

// Exercise the actual Drop implementations with a recording FragmentArena.
mod releases {
    use exact_layout::FragmentId;
    include!("gd_holds.rs");
    include!("gd_recorder.rs");

    pub(super) fn check(input: &[u32]) {
        let (len, mask, taken) = (input[0] as usize, input[1], input[2] as usize);
        let arena = FragmentArena::default();
        let mut guard = PrebuiltGuard::new(&arena, len);
        for i in 0..len {
            if mask & (1 << i) != 0 {
                guard.set(i, FragmentId(i as u32));
                guard.set(i, FragmentId(64 + i as u32));
            }
        }
        for (j, &id) in input[3..3 + taken].iter().enumerate() {
            assert_eq!(guard.has(2 * j), id != 0);
            assert_eq!(guard.take(2 * j).map_or(0, |id| id.0 + 1), id);
            assert!(!guard.has(2 * j));
            assert!(guard.take(2 * j).is_none());
        }
        drop(guard);
        let mut refs = ChildFragments::default();
        refs.arena = Some(arena.clone());
        for i in 0..len {
            let holds = refs.holds.get_or_insert_with(|| Holds::new(0));
            assert_eq!(holds.call(5, 0, 128 + i as u32), 0);
        }
        if mask & 1 != 0 {
            refs.put_root(FragmentId(0));
        }
        drop(refs);
        assert_eq!(&arena.0.borrow()[..], &input[3 + taken..]);
    }
}

#[test]
fn grid_support_handoffs() {
    let mut counts = [0; 2];
    for row in include_str!("gd_loans.tsv").lines() {
        let words = row[2..]
            .as_bytes()
            .chunks_exact(8)
            .map(|chunk| {
                u32::from_str_radix(core::str::from_utf8(chunk).unwrap(), 16)
                    .unwrap()
                    .swap_bytes()
            })
            .collect::<Vec<_>>();
        let (input, expected) = words[3..].split_at(words[1] as usize);
        assert_eq!(expected.len(), words[2] as usize);
        match words[0] {
            6 => pool_loan(input, expected),
            7 => releases::check(input),
            _ => unreachable!(),
        }
        counts[words[0] as usize - 6] += 1;
    }
    println!("grid handoffs {} {}", counts[0], counts[1]);
}
