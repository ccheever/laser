pub fn observe(parts: u32, hex: &str) -> Result<Vec<u8>,String> {
    // Same payload selection as in build. The source is inserted by
    // the harness up to the original BuiltTs constructor.
    let mut parts=(0..parts).map(|i| if i==2 {hex.to_owned()} else {String::new()});
    let io_error=|message:String| message;
    PAYLOAD
    Ok(bytecode.unwrap_or_default())
}
