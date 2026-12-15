struct LitRow {
    data: [f32; 16],
}
struct Atlas {
    shadow_tiles: Vec<(RowKey, [f32; 2])>,
}
include!("original_tile.rs");
fn tiles() {
    let owner = |byte: u8| Owner::Instance {
        scope: (0, u32::MAX),
        key: vec![byte].into(),
    };
    let scope = Some(ViewId(2));
    let part = producer::LAMP_PART;
    let atlas = Atlas {
        shadow_tiles: (0..4)
            .map(|i| {
                (
                    (scope, owner(i * 2 + 1), part),
                    [(6 * i + 1) as f32, (i + 1) as f32],
                )
            })
            .collect(),
    };
    let mut answer = vec![];
    for (_, pair) in &atlas.shadow_tiles {
        answer.extend(pair.map(f32::to_bits));
    }
    for i in 0..9 {
        let mut light = LitRow { data: [0.; 16] };
        atlas.lookup(&scope, &owner(i), &part, &mut light);
        answer.extend([light.data[13], light.data[14]].map(f32::to_bits));
    }
    std::fs::write(
        "tiles.bin",
        answer
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
}
