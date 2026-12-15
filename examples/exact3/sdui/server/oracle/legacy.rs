fn legacy_cases() {
    let digest = sample_manifest().envelope_digest();
    for i in 0..4 {
        let mut builder = ScreenBuilder::new("notes-feed", "Notes Feed", digest);
        let mut s = vec![];
        let mut args = vec![];
        let mut span = |v: &str| {
            let start = s.len() as u64;
            s.extend(v.as_bytes());
            start | ((v.len() as u64) << 32)
        };
        let mut add = |kind: u64, parent: u16, x: &str, y: &str, fb: Option<u16>| {
            let index = match kind {
                0 => builder.column(parent),
                1 => builder.row(parent),
                4 => builder.text(parent, x),
                6 => builder.button_server_action(parent, x, y),
                128 => builder.island(parent, x, y, fb),
                _ => builder.deferred_slot(parent, x, y),
            };
            args.extend([
                kind,
                parent as u64,
                span(x),
                span(y),
                fb.unwrap_or(u16::MAX) as u64,
            ]);
            index
        };
        let root = add(0, if i == 2 { 0 } else { u16::MAX }, "", "", None);
        if i < 2 {
            let island = add(128, root, "NoteComposer", "header", None);
            add(
                4,
                island,
                if i == 0 {
                    "Remote Header v1"
                } else {
                    "Remote Header v2"
                },
                "",
                None,
            );
            if i == 0 {
                let fb = add(4, root, "Upgrade app for Rich Editor", "", None);
                add(128, root, "FutureRichEditor", "main", Some(fb));
                add(129, root, "feed_tail", "Loading feed...", None);
                add(6, root, "Save", "save_note", None);
            }
        }
        if i == 3 {
            let row = add(1, root, "", "", None);
            add(4, row, "café", "", None);
        }
        let version = i as u32 + 1;
        let (status, wire) = match builder.try_encode_skeleton(version) {
            Ok((_, bytes)) => (0, bytes),
            Err(exact_sdui_wire::WireError::CyclicParent) => (6, vec![]),
            Err(e) => panic!("{e:?}"),
        };
        let input: Vec<_> = args.into_iter().flat_map(u64::to_le_bytes).collect();
        test("builder",i,format!("ss_check_builder(s: {},input: {},digest: {digest},version: {version},status: {status},wire: {})",bytes(&s),bytes(&input),bytes(&wire)));
    }
}
