fn ks_schema_rows(schema: &Schema) -> Vec<u8> {
    let mut bytes = Vec::new();
    for row in &schema.styles {
        bytes.extend(u32::try_from(row.field.len()).unwrap().to_le_bytes());
        bytes.extend(u32::try_from(row.codec.len()).unwrap().to_le_bytes());
        bytes.push(
            u8::from(row.rare)
                | (u8::from(row.inherited) << 1)
                | (u8::from(row.cold) << 2)
                | (u8::from(row.separate) << 3)
                | (u8::from(row.admits_auto) << 4)
                | (u8::from(row.refuses_percent) << 5)
                | (u8::from(row.ends) << 6),
        );
        bytes.extend(row.field.as_bytes());
        bytes.extend(row.codec.as_bytes());
    }
    bytes
}
