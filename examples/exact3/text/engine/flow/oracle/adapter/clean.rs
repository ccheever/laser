    if !work.can_wait_for_shaping {
        let mut it = items.iter();
        if let (Some(item), None) = (it.next(), it.next()) {
            let plain = engine_k::te_flow_clean(
                items.text().as_bytes(),
                u32::from(item.kind != ItemKind::Text),
                item.style.try_into().unwrap(),
                item.bytes.start.try_into().unwrap(),
                item.bytes.end.try_into().unwrap(),
                item.source.start.try_into().unwrap(),
                item.source.end.try_into().unwrap(),
            ).unwrap();
            if plain {
                return Flow::from_plain_text(items.text());
            }
        }
    }
