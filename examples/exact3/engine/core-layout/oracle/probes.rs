pub(crate) fn check_size() {
    assert!(TextCopy::new(usize::MAX, true).is_err());
    for len in [1, 4097] {
        let copy = TextCopy::new(len, true).unwrap();
        match copy.histogram.unwrap().pending {
            PendingLines::Single(v) => cl_abi::observed(v.len(), 4),
            PendingLines::Windows { keys, totals } => {
                cl_abi::observed((keys.len(), totals.len()), (90, 90))
            }
        }
    }
}

pub(crate) fn check_summary() {
    let mut d = crate::inspectable_driver();
    d.begin();
    let id = SlotId::initial(1);
    assert!(d
        .mount(
            id,
            None,
            LayoutKind::Text,
            &ComputedStyle::default(),
            "",
            None
        )
        .unwrap());
    d.nodes.find_mut(&slot_key(id)).unwrap().text = DriverText::from_owned("ab\nx".to_owned());
    d.releafed = vec![id];
    let slices = LayoutCheckpoints::default();
    {
        let mut step = std::pin::pin!(d.summarize_measured_text(&slices));
        loop {
            if let core::task::Poll::Ready(result) =
                slices.poll(step.as_mut(), &mut Budget::new(100))
            {
                result.unwrap();
                break;
            }
        }
    }
    let m = d.nodes.find(&slot_key(id)).unwrap();
    cl_abi::observed(&*m.text.0.as_ref().unwrap().lengths, &[(1, 1), (2, 1)]);
    while d.rollback().is_none() {}
}
