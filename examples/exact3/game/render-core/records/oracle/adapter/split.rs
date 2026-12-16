fn split_spans(store: &Store, spans: SpanList) -> (SpanList, Vec<u16>) {
    let active = store
        .clips
        .as_deref()
        .is_some_and(ClipTable::has_active_refs);
    let order = store.order.bytes(0, store.order.len());
    let rows = store.records.bytes(0, store.records.len());
    let mut cuts = Vec::new();
    let mut clips = Vec::new();
    let mut plan = k::RcClipPlan::default();
    let mut output = [k::RcClipRun::default(); 64];
    for chunk in spans.chunks(u32::MAX as usize) {
        let words: Vec<_> = chunk
            .iter()
            .map(|&(a, b)| (u64::from(a) << 32) | u64::from(b))
            .collect();
        plan.span = 0;
        loop {
            plan = k::rc_clip_plan(active, &words, order, rows, plan, &mut output).unwrap();
            assert_ne!(plan.status, 3, "invalid order mirror");
            for run in &output[..plan.used as usize] {
                cuts.push((run.start, run.end));
                clips.push(run.slot.try_into().unwrap());
            }
            if plan.status != 2 {
                break;
            }
        }
    }
    if plan.status == 1 {
        (cuts, clips)
    } else {
        (spans, Vec::new())
    }
}
