fn split_spans(store: &Store, spans: SpanList) -> (SpanList, Vec<u16>) {
    if !store
        .clips
        .as_deref()
        .is_some_and(ClipTable::has_active_refs)
    {
        return (spans, Vec::new());
    }
    let order = store.order.bytes(0, store.order.len());
    let rows = store.records.bytes(0, store.records.len());
    let mut cuts = Vec::with_capacity(spans.len());
    let mut clips = Vec::with_capacity(spans.len());
    let mut any = false;
    for &(mut at, end) in &spans {
        while at < end {
            let run = k::rc_clip_split(order, rows, at, end, any).unwrap();
            assert!(run.invalid == 0 && run.end > at);
            cuts.push((at, run.end));
            clips.push(run.clip.try_into().unwrap());
            any = run.any_clipped != 0;
            at = run.end;
        }
    }
    if any {
        (cuts, clips)
    } else {
        (spans, Vec::new())
    }
}
