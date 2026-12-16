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
    let total = items.items().len().try_into().unwrap();
    loop {
        let next = owner.request(0, total).unwrap();
        let status = match next {
            -3 => {
                // The plain probe precedes any style access, even for an empty table.
                let row = items.descriptor(0, 0);
                if engine_k::te_flow_clean(items.text().as_bytes(), row[0], row[3],
                                           row[8], row[9], row[4], row[5]).unwrap() {
                    return Flow::from_plain_text(items.text());
                }
                continue;
            }
            -2 => owner.finish(0).unwrap(),
            i => {
                let i = usize::try_from(i).expect("invalid item request");
                let mode = styles.get(items.items()[i].style).map_or(u32::MAX, |s| s.white_space as u32);
                let row = items.descriptor(i, mode);
                let text = &items.text().as_bytes()[row[8] as usize..row[9] as usize];
                owner.ingest(0, text, &row[..8], u32::MAX).unwrap()
            }
        };
        work.steps = owner.steps(0).unwrap();
        match status {
            0 if next == -2 => return Flow::projected(&mut owner, items),
            0 => (),
            1 => checkpoint().await,
            e => panic!("flow refused {e}"),
        }
    }
}
