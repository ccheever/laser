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
    for (i, item) in items.iter().enumerate() {
        let row = items.descriptor(i, item, styles);
        let text = &items.text().as_bytes()[row[8] as usize..row[9] as usize];
        loop {
            let status = owner.ingest(0, text, &row[..8], u32::MAX).unwrap();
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
    Flow::projected(&mut owner, items)
}
