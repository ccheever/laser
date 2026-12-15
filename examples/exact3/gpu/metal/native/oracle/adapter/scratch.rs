pub(crate) fn private_buffer(
    device: &ProtocolObject<dyn MTLDevice>,
    bytes: usize,
) -> Result<Obj<dyn MTLBuffer>, String> {
    let limit = device.maxBufferLength() as u64;
    let mut request = gm_limits::gm_native_scratch(bytes as u64, limit, false, false).unwrap();
    let mut buffer = None;
    loop {
        match request {
            0 => return Ok(buffer.unwrap()),
            1 => return Err("indirect scratch exceeds Metal buffer limit".into()),
            2 => {
                buffer = device.newBufferWithLength_options(bytes, MTLResourceOptions::StorageModePrivate);
                request = gm_limits::gm_native_scratch(bytes as u64, limit, true, buffer.is_some()).unwrap();
            }
            3 => return Err("Metal indirect scratch allocation failed".into()),
            _ => unreachable!("invalid scratch request"),
        }
    }
}
