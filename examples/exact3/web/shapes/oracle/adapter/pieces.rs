struct PieceTable {
    words: Vec<u32>,
    fields: Vec<String>,
}
fn pieces(source: &str) -> Result<PieceTable, String> {
    let mut words = vec![0, 0];
    let mut fields = Vec::new();
    for piece in exact_markdown::pieces(source) {
        use exact_markdown::Role;
        let mut request = [
            piece.atom.is_some() as u32,
            (piece.role == Role::Link) as u32,
            0,
        ];
        let reply = crate::shapes_bridge::emit(34, &request, &[&piece.href, ""]);
        if let Some(reason) = reply.strip_prefix('E') {
            return Err(reason.to_owned());
        }
        let href = reply.strip_prefix('Q').unwrap_or("");
        let link = if reply.starts_with('Q') {
            let resolved;
            let scheme = if !crate::shapes_bridge::allowed(&piece.href) {
                None
            } else if crate::shapes_bridge::emit(64, &[], &[href]) == "A" {
                Some("https")
            } else {
                resolved = url::Url::parse("https://markup.invalid/")
                    .and_then(|u| u.join(href))
                    .ok();
                resolved.as_ref().map(url::Url::scheme)
            };
            request[2] = 1 + scheme.is_some() as u32;
            crate::shapes_bridge::emit(34, &request, &[&piece.href, scheme.unwrap_or("")]) == "A"
        } else {
            false
        };
        let flags = piece.italic as u32
            | (piece.mono as u32) << 1
            | (piece.strike as u32) << 2
            | (link as u32) << 3
            | (matches!(piece.role, Role::Marker | Role::Quote) as u32) << 4
            | (piece.hang as u32) << 5;
        words.extend([flags, piece.weight as u32]);
        let metrics =
            crate::shapes_bridge::emit(33, &[piece.scale.to_bits(), piece.indent.to_bits()], &[]);
        let (scale, indent) = metrics.split_once(',').unwrap();
        fields.extend([
            piece.text,
            href.to_owned(),
            scale.to_owned(),
            indent.to_owned(),
        ]);
    }
    Ok(PieceTable { words, fields })
}
