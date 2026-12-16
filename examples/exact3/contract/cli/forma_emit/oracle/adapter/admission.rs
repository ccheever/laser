fn css_header(app: &contract::forma_params::AppParams, file: bool, stage: u32) -> Vec<u8> {
    let mut header = crate::fe::app_completion(app);
    header.extend(u32::from(file).to_le_bytes());
    header.extend(stage.to_le_bytes());
    header
}

fn next_css(
    header: Vec<u8>,
    first: usize,
    tokens: &[Token],
    said: &[Refusal],
    refused: &mut Vec<(String, String)>,
) -> (bool, Vec<Token>, Vec<String>) {
    let input = refusal_fields(header, first, tokens, said);
    let response = crate::fe::call(ffi::cli_fe_css_turn, &input);
    let mut outside = Vec::new();
    let mut next = Vec::new();
    for (tag, name, value) in crate::fe::pairs(&response[1..]) {
        match tag {
            4 => refused.push((name, value)),
            5 => outside.push(name),
            0..=3 => next.push(Token {
                name,
                value,
                fixed: tag & 2 != 0,
                note: (tag & 1 != 0).then_some("its fallback dropped: a token is never undefined"),
            }),
            _ => unreachable!(),
        }
    }
    (response[0] == b'R', next, outside)
}
