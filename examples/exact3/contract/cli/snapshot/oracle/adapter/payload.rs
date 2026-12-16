/// Charge the two JSON documents together.
pub fn payload_bytes(kind:&str, generation:&str, shape:&str, state:&Value) -> Result<usize,String> {
    let mut loan=Vec::new();
    encode_snapshot_value(state,&mut loan);
    let size=cli_k::cli_payload_bytes(kind.as_bytes(),generation.as_bytes(),shape.as_bytes(),&loan).unwrap();
    assert_ne!(size,-2);
    if size<0 {
        Err(format!("attributes and state budget {} bytes (conservative JSON bound); the limit is 4096 bytes; shorten the state",-size))
    } else {
        Ok(size as usize)
    }
}
