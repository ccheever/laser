struct PieceTable {
    words: Vec<u32>,
    fields: Vec<String>,
}
fn pieces(source: &str) -> Result<PieceTable, String> {
    let mut words = vec![0, 0];
    let mut fields = Vec::new();
    for piece in exact_markdown::pieces(source) {
        use exact_markdown::Role;
        let role = match piece.role {
            Role::Link => 1,
            Role::Marker => 2,
            Role::Quote => 3,
            _ => 0,
        };
        let mut request = [
            piece.atom.is_some() as u32,
            role,
            piece.italic as u32,
            piece.mono as u32,
            piece.strike as u32,
            piece.hang as u32,
            piece.scale.to_bits(),
            piece.indent.to_bits(),
            0,
        ];
        let mut reply = crate::shapes_bridge::emit(75, &request, &[&piece.href, ""]);
        if reply == "P" {
            request[8] = if crate::shapes_bridge::allowed(&piece.href) {
                1
            } else {
                2
            };
            reply = crate::shapes_bridge::emit(75, &request, &[&piece.href, ""]);
        }
        if let Some(href) = reply.strip_prefix('Q') {
            let url = url::Url::parse("https://markup.invalid/")
                .and_then(|u| u.join(href))
                .ok();
            request[8] = 3;
            reply = crate::shapes_bridge::emit(
                75,
                &request,
                &[&piece.href, url.as_ref().map_or("", url::Url::scheme)],
            );
        }
        if let Some(reason) = reply.strip_prefix('E') {
            return Err(reason.to_owned());
        }
        let (flags, data) = reply.strip_prefix('R').unwrap().split_once(';').unwrap();
        let (metrics, href) = data.split_once(';').unwrap();
        let (scale, indent) = metrics.split_once(',').unwrap();
        words.extend([flags.parse::<u32>().unwrap(), piece.weight as u32]);
        fields.extend([
            piece.text,
            href.to_owned(),
            scale.to_owned(),
            indent.to_owned(),
        ]);
    }
    Ok(PieceTable { words, fields })
}
