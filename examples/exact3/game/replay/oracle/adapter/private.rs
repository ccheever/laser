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
    #[cfg(gr_overlay)]
    let result = codec::frame_bytes(frame.0, &frame.1);
    #[cfg(not(gr_overlay))]
    let result = exact_game_data::encode(&frame);
    Ok(result)
}

pub fn audit_inspection(input: &[u8], capsule: bool) -> Result<(u64, Vec<u8>), String> {
    #[cfg(gr_overlay)]
    let saved = codec::saved(input, capsule);
    #[cfg(not(gr_overlay))]
    let saved = if capsule {
        exact_game_core::Sim::inspect_capsule(input)
    } else {
        exact_game_core::Sim::inspect(input)
    };
    saved
        .map(|h| (h.tick.0, h.arguments.to_vec()))
        .map_err(|e| format!("{e:?}"))
}
