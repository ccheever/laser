fn block_packet(base: &str, at: Option<usize>, start: &str, tokens: &[Token]) -> Vec<u8> {
    let mut fields = vec![base, start];
    for token in tokens {
        fields.extend([
            token.name.as_str(),
            token.value.as_str(),
            if token.fixed { "1" } else { "" },
        ]);
    }
    crate::fe::packet(at.unwrap_or(u32::MAX as usize), 0, &fields)
}
