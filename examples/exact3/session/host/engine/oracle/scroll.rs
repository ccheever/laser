// Appended only to the installed probe's scratch library.
pub fn verify_scroll_journal() {
    use exact_session_host::ScrollMotion::*;
    let mut journal = Journal::default();
    for motion in [
        Start,
        End,
        By(-0.0),
        Offset(f64::from_bits(0x7ff8_0000_0000_0042)),
    ] {
        let i = journal.len();
        journal
            .try_push((
                Record::Scroll {
                    test_id: "β".into(),
                    motion,
                },
                None,
            ))
            .unwrap();
        let Some((
            Record::Scroll {
                test_id,
                motion: got,
            },
            None,
        )) = journal.get(i)
        else {
            panic!("missing scroll")
        };
        assert_eq!(test_id, "β");
        match (motion, got) {
            (Start, Start) | (End, End) => {}
            (By(a), By(b)) | (Offset(a), Offset(b)) => assert_eq!(a.to_bits(), b.to_bits()),
            _ => panic!("wrong scroll motion"),
        }
        assert!(journal.objects.is_empty());
    }
    journal.clear();
    assert_eq!(journal.len(), 0);
}
