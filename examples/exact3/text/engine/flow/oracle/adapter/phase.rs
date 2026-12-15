pub(crate) async fn collapsed(
    items: &Items,
    styles: &[TextStyle],
    places: bool,
    boxes: bool,
    work: &mut crate::work::Work,
) -> Flow {
    use crate::work::checkpoint;
    let mut owner = paragraph_k::host::Session::new(1).unwrap();
    owner.create(0).unwrap();
    let flags = places as u32 | ((boxes as u32) << 1);
    assert!(owner.begin(0, flags, work.steps, work.can_wait_for_shaping as u8).unwrap());
    let mut payloads = Vec::new();
    for item in items.iter() {
        let text = &items.text().as_bytes()[item.bytes.clone()];
        let meta = flow_meta(item, styles);
        payloads.push(item);
        loop {
            let status = owner.ingest(0, text, &meta, u32::MAX).unwrap();
            work.steps = owner.steps(0).unwrap();
            match status {
                0 => break,
                1 => checkpoint().await,
                e => panic!("flow item refused {e}"),
            }
        }
    }
    loop {
        let status = owner.finish(0).unwrap();
        work.steps = owner.steps(0).unwrap();
        match status {
            0 => break,
            1 => checkpoint().await,
            e => panic!("flow refused {e}"),
        }
    }
    // Publication converts the compact rows into the pinned Rust Flow
    // representation. Atomic and box rows keep their original typed payload.
    let n = usize::try_from(owner.count(0).unwrap()).unwrap();
    let mut flow = Flow::with_capacity(items.text().len(), n);
    let mut page = [0; 6 * 128];
    for start in (0..n).step_by(128) {
        let rows = &mut page[..(n-start).min(128)*6];
        assert!(owner.read(0, start as u32, rows).unwrap());
        for r in rows.chunks_exact(6) {
            assert_eq!(r[0] as usize, flow.text.len());
            let cp = char::from_u32(r[1] & 0x1fffff).unwrap();
            let kind = match r[1] >> 24 {
                0 => ItemKind::Text,
                1 => ItemKind::ForcedBreak,
                2 => ItemKind::Tab,
                3 => ItemKind::SoftHyphen,
                4 => ItemKind::EmptyInline {decorated:false},
                5 => ItemKind::EmptyInline {decorated:true},
                6 => ItemKind::BidiControl(cp),
                7 | 8 => payloads[r[5] as usize].kind.clone(),
                _ => panic!("invalid cell tag"),
            };
            flow.push_raw(cp, r[2] as usize..r[3] as usize, r[4] as usize, kind);
        }
    }
    let n = usize::try_from(owner.edge_count(0).unwrap()).unwrap();
    for start in (0..n).step_by(128) {
        let rows = &mut page[..(n-start).min(128)*2];
        assert!(owner.read_edges(0, start as u32, rows).unwrap());
        for pair in rows.chunks_exact(2) {
            let mut edge = payloads[pair[1] as usize].clone();
            edge.bytes = pair[0] as usize..pair[0] as usize;
            flow.edges.push(edge);
        }
    }
    flow.finish_indices();
    flow
}
