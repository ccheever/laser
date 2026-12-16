// Each piece is valid UTF-8. The K state, including a possible unfinished
// token, belongs to this one field and goes away on the first match.
fn field_parts(mut value: &str, auto: u8, sensitive: u8, width: usize) -> bool {
    let mut state = [0; 22];
    loop {
        let end = value.floor_char_boundary(width);
        let (piece, rest) = value.split_at(end);
        let last = rest.is_empty();
        let answer = web_derives_field_part(
            piece.as_bytes(), auto, sensitive, last as u8, &mut state,
        ).unwrap();
        match answer {
            1 => return true,
            0 if last => return false,
            0 => value = rest,
            _ => panic!("invalid field state {answer}"),
        }
    }
}
