// Lend the typed map in its iteration order. K writes both structs.
pub(crate) fn encode(table: &Provenance) -> Vec<u8> {
    let mut text = Vec::new();
    let mut rows = Vec::with_capacity(table.elements.len() * 6);
    for (name, range) in &table.elements {
        text.extend_from_slice(name.as_bytes());
        rows.push(text.len() as u64);
        text.extend_from_slice(range.file.as_bytes());
        rows.extend_from_slice(&[
            text.len() as u64,
            range.start as u64,
            range.end as u64,
            range.line as u64,
            range.column as u64,
        ]);
    }
    crate::diagnostic::bytes(|dst| {
        k::web_records_table(
            table.version,
            table.inputs_sha256.as_bytes(),
            &text,
            &rows,
            dst,
        )
    })
}
