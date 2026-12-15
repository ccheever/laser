struct PieceTable {
    words: Vec<u32>,
    fields: Vec<String>,
}
fn pieces(source: &str) -> Result<PieceTable, String> {
    let mut words = vec![0, 0];
    let mut fields = Vec::new();
    for piece in exact_markdown::pieces(source) {
        use exact_markdown::Role;
        if piece.atom.is_some() {
            return Err("markup atoms need their own reader activation".into());
        }
        let href = piece.href.trim();
        let link = piece.role == Role::Link
            && !href.is_empty()
            && crate::sanitize::admit_url_scheme(&piece.href, crate::sanitize::UrlSink::Href, &[])
                .is_ok()
            && url::Url::parse("https://markup.invalid/")
                .and_then(|u| u.join(href))
                .is_ok_and(|u| matches!(u.scheme(), "http" | "https" | "mailto" | "tel"));
        let flags = piece.italic as u32
            | (piece.mono as u32) << 1
            | (piece.strike as u32) << 2
            | (link as u32) << 3
            | (matches!(piece.role, Role::Marker | Role::Quote) as u32) << 4
            | (piece.hang as u32) << 5;
        words.extend([flags, piece.weight as u32]);
        fields.extend([
            piece.text,
            href.to_owned(),
            if piece.scale == 1.0 {
                String::new()
            } else {
                piece.scale.to_string()
            },
            if piece.indent > 0.0 {
                piece.indent.to_string()
            } else {
                String::new()
            },
        ]);
    }
    Ok(PieceTable { words, fields })
}
