// Only linked into the entry-point audit. Exercise the real C emitter on
// both sides of the cap, including the exact size after JSON formatting.
pub unsafe fn seed_drops(p: *mut c_void) {
    let drop = |len| {
        GestureCommitKind::ReorderDrop(Box::new(exact_motion::gesture::ReorderDropCommit {
            item_key: "a".repeat(len),
            before_key: None,
            from_list_id: "source".into(),
            to_list_id: "dest".into(),
        }))
    };
    let overhead = drop(0).format_payload().len();
    let events = [1023, 1024, 1025]
        .into_iter()
        .map(|len| {
            let kind = drop(len - overhead);
            assert_eq!(kind.format_payload().len(), len);
            GestureProgramEvent::Commit(GestureCommit {
                node: len as u64,
                kind,
            })
        })
        .collect();
    (*p.cast::<AppleGestureSession>()).record_events(events);
}
