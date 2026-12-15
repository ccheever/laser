        let (tag, payload) = match kind {
            ItemKind::Text => (0,0),
            ItemKind::InlineBoxStart { .. } => (1,0),
            ItemKind::InlineBoxEnd { .. } => (2,0),
            ItemKind::EmptyInline { .. } => (3,0),
            ItemKind::AtomicInline { .. } => (4,0),
            ItemKind::ForcedBreak => (5,0),
            ItemKind::Tab => (6,0),
            ItemKind::SoftHyphen => (7,0),
            ItemKind::BidiControl(cp) => (8,cp as u32),
        };
        let mut buf = [0;4];
        let s: &str = match engine_k::te_items_push(tag, payload).unwrap() {
            -2 => panic!("use push_text for text"),
            -1 => "",
            cp => char::from_u32(cp as u32).unwrap().encode_utf8(&mut buf),
        };
