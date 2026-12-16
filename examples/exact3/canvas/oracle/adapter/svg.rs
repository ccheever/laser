fn svg(text: &str, d: &mut PathData) {
    let mut bytes = vec![0; 128];
    let mut state = [0; 12];
    let mut cursor = [0.; 4];
    loop {
        let n = port_canvas::ffi::canvas_path_string(
            text.as_bytes(),
            &mut bytes,
            &mut state,
            &mut cursor,
        )
        .unwrap();
        if n != 0 {
            bytes.truncate(n as usize);
            break;
        }
        bytes.resize({ assert!(bytes.len() < u32::MAX as usize, "output reaches the 2^32-1 element K slice limit"); (bytes.len() * 2).min(u32::MAX as usize) }, 0);
    }
    d.outline = state;
    d.cursor = cursor;
    d.bytes = bytes;
}
