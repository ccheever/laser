// Compiled only into the differential executables, in separate copies
// of the stock crate and of the overlay. Never linked into Cargo tests.
pub fn audit_token(which: &str, input: &str) -> Result<Vec<u8>, Error> {
    match which {
        "name" => Ok(text::name(input).into_bytes()),
        "hex" => Ok(text::hex(input.as_bytes()).into_bytes()),
        "unname" => text::unname(input).map(String::into_bytes),
        "unhex" => text::unhex(input),
        _ => unreachable!(),
    }
}

pub fn audit_frame(input: &[u8]) -> Result<Vec<u8>, exact_game_data::DecodeError> {
    #[cfg(gr_overlay)]
    let frame = codec::decoded_frame(input)?;
    #[cfg(not(gr_overlay))]
    let frame: capsule::FrameData = exact_game_data::decode(input)?;
    Ok(exact_game_data::encode(&frame))
}
