    let input = [
        node.node_type as u8,
        s.field_sizing as u8,
        node.children().is_empty() as u8,
        matches!(size[0], LengthValue::Auto) as u8,
        matches!(size[1], LengthValue::Auto) as u8,
    ];
    let mut d = [0; 10];
    assert_eq!(cli_k::cli_layout_leaf(&input, &mut d).unwrap(), 10);
    let leaf_sizing = match d[0] {
        0 => LeafSizing::Intrinsic,
        1 => LeafSizing::BlockText,
        2 => LeafSizing::Replaced { ratio_from_host: true },
        _ => panic!("invalid K leaf"),
    };
    if d[1] == 1 {
        size = [
            LengthValue::Px(f32::from_le_bytes(d[2..6].try_into().unwrap())),
            LengthValue::Px(f32::from_le_bytes(d[6..10].try_into().unwrap())),
        ];
    }
