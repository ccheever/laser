// Encoding shared by the recorder and the integrated facade.
fn intern(text: &mut Vec<u8>, s: &str) -> u64 {
    let start = u32::try_from(text.len() + 2).unwrap() as u64;
    text.extend_from_slice(s.as_bytes());
    (u64::from(u32::try_from(s.len()).unwrap()) << 32) | start
}
fn viewport(r: &ReorderViewport) -> [u64; 9] {
    [
        r.document_x,
        r.top_clip,
        r.origin[0],
        r.origin[1],
        r.size[0],
        r.size[1],
        r.offset,
        r.maximum,
        r.extent,
    ]
    .map(f64::to_bits)
}
fn packet(
    lists: &[ReorderListDesc],
    handles: &[ReorderHandleDesc],
    now: f64,
    env: &[u64],
) -> (Vec<u64>, Vec<u8>) {
    let mut words = vec![0; 64 + lists.len() * 18 + handles.len() * 4];
    let mut text = Vec::new();
    words[2] = lists.len() as u64;
    words[3] = handles.len() as u64;
    words[52..55].copy_from_slice(&[env[0], env[1], now.to_bits()]);
    for (i, l) in lists.iter().enumerate() {
        let base = 64 + 18 * i;
        let at = words.len() as u64;
        words[base..base + 16].copy_from_slice(&[
            l.list_node,
            intern(&mut text, &l.list_id),
            l.group.as_ref().map_or(0, |s| intern(&mut text, s)),
            l.document_x.to_bits(),
            l.top_clip.to_bits(),
            l.viewport_origin[0].to_bits(),
            l.viewport_origin[1].to_bits(),
            l.viewport_size[0].to_bits(),
            l.viewport_size[1].to_bits(),
            l.scroll_y.to_bits(),
            l.max_scroll_y.to_bits(),
            l.content_extent.to_bits(),
            l.total_count as u64,
            l.first_y.to_bits(),
            at,
            l.slots.len() as u64,
        ]);
        for s in &l.slots {
            words.extend([
                s.row_node,
                s.logical_index as u64,
                intern(&mut text, &s.key),
                s.y.to_bits(),
                s.height.to_bits(),
            ]);
        }
    }
    for (i, h) in handles.iter().enumerate() {
        let j = 64 + 18 * lists.len() + 4 * i;
        words[j..j + 4].copy_from_slice(&[
            h.handle_node,
            h.row_node,
            h.list_node,
            h.disabled as u64,
        ]);
    }
    words[0] = words.len() as u64;
    words[55] = text.len() as u64;
    (words, text)
}
fn snapshot(engine: &Engine) -> [u64; 21] {
    let mut e = [0; 21];
    e[0] = engine.now().to_bits();
    e[1] = engine.is_still() as u64;
    e[2] = engine.settle_time().is_some() as u64;
    for (i, p) in [Property::Translate, Property::Scale, Property::Opacity]
        .into_iter()
        .enumerate()
    {
        for (j, val) in [
            engine.value(REORDER_OVERLAY_NODE, p),
            engine.target(REORDER_OVERLAY_NODE, p),
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(v) = val {
                let at = 3 + 6 * i + 3 * j;
                e[at..at + 3].copy_from_slice(&[1, v.x.to_bits(), v.y.to_bits()]);
            }
        }
    }
    e
}
fn ptr(
    id: u32,
    phase: PointerPhase,
    x: f64,
    y: f64,
    time: f64,
    chain: &[u64],
    slop: f64,
) -> Vec<u64> {
    let mut v = vec![
        time.to_bits(),
        id as u64,
        phase as u64,
        x.to_bits(),
        y.to_bits(),
        slop.to_bits(),
    ];
    v.extend(chain);
    v
}
fn action_words(node: u64, action: ReorderStepAction) -> [u64; 4] {
    let (kind, target) = match action {
        ReorderStepAction::MoveUp => (0, 0),
        ReorderStepAction::MoveDown => (1, 0),
        ReorderStepAction::MoveToList(id) => (2, id),
    };
    [0, node, kind, target]
}
