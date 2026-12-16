fn refusal_fields(mut header: Vec<u8>, first: usize, tokens: &[Token], said: &[Refusal]) -> Vec<u8> {
    let widths: Vec<_> = said.iter().map(|r| crate::fe::width(r.line.unwrap_or(u32::MAX as usize))).collect();
    let mut fields = Vec::new();
    for token in tokens {
        let tag = usize::from(token.note.is_some()) | (usize::from(token.fixed) << 1);
        fields.extend([token.name.as_str(), token.value.as_str(), ["\0", "\x01", "\x02", "\x03"][tag]]);
    }
    for (r, line) in said.iter().zip(&widths) {
        fields.extend([line.as_str(), r.id.as_str(), r.message.as_str(), r.shown.as_str()]);
    }
    header.extend(crate::fe::packet(first, tokens.len(), &fields));
    header
}
