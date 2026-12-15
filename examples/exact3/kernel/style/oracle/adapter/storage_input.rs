fn ks_pack_storage(schema: &Schema) -> (Vec<u8>, Vec<u64>) {
    let (mut rows, mut words) = (Vec::new(), Vec::new());
    for row in &schema.styles {
        let (ty, text, data) = ks_raw_default(&row.default);
        for len in [row.field.len(), row.codec.len(), text.len(), data.len()] {
            rows.extend(u32::try_from(len).unwrap().to_le_bytes());
        }
        rows.push(
            u8::from(row.rare)
                | (u8::from(row.inherited) << 1)
                | (u8::from(row.cold) << 2)
                | (u8::from(row.separate) << 3)
                | (u8::from(row.admits_auto) << 4)
                | (u8::from(row.refuses_percent) << 5)
                | (u8::from(row.ends) << 6),
        );
        rows.push(ty as u8);
        rows.extend(row.field.as_bytes());
        rows.extend(row.codec.as_bytes());
        rows.extend(text.as_bytes());
        words.extend(data);
    }
    (rows, words)
}
