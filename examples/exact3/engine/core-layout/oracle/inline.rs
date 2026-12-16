pub fn font_index(family: u16, slant: u8) -> u32 {
    face_font_id(
        exact_core::style_ir::TextFace {
            family,
            slant,
            numeric: 0,
        },
        16.,
    )
    .0
}

// The line store is private to the job. Exercise the actual driver entry
// points in both the stock recorder and the instrumented adapter.
pub fn line_history() -> Vec<u32> {
    let mut d = crate::inspectable_driver();
    d.inline = Some(Box::new(InlineState::new(Rc::new(RefCell::new(
        DeterministicShaper::default(),
    )))));
    let mut trace = vec![];
    let a = SlotId { slot: 9, generation: 4 };
    let b = SlotId { slot: 9, generation: 5 };
    let read = |d: &CoreLayoutDriver, id: SlotId| {
        let inline = d.inline.as_ref().unwrap();
        inline.lines.get(&id).copied()
    };
    assert!(d.is_tier2_text(LayoutKind::Text, &ComputedStyle::default()));
    d.record_inline_lines(a, Some(LinesId(0)));
    d.txn_active = true;
    d.record_inline_lines(b, Some(LinesId(u32::MAX)));
    d.clear_inline_lines(a);
    trace.extend([read(&d, a).is_some() as u32, read(&d, b).unwrap().0]);
    d.rollback_inline();
    trace.extend([read(&d, a).unwrap().0, read(&d, b).is_some() as u32]);
    d.record_inline_lines(a, Some(LinesId(14)));
    d.commit_inline();
    d.rollback_inline();
    trace.push(read(&d, a).unwrap().0);
    d.txn_active = false;
    trace
}

pub fn line_driver() -> impl FnMut(u32, bool, u32, u32, u32) -> u64 {
    let mut d = crate::inspectable_driver();
    d.inline = Some(Box::new(InlineState::new(Rc::new(RefCell::new(
        DeterministicShaper::default(),
    )))));
    move |op, txn, slot, generation, line| {
        d.txn_active = txn;
        let id = SlotId { slot, generation };
        match op {
            0 => (),
            1 => d.record_inline_lines(id, Some(LinesId(line))),
            2 => d.clear_inline_lines(id),
            3 => d.commit_inline(),
            4 => d.rollback_inline(),
            _ => unreachable!(),
        }
        let inline = d.inline.as_ref().unwrap();
        inline.lines.get(&id).copied()
            .map_or(0, |v| (1u64 << 32) | u64::from(v.0))
    }
}
