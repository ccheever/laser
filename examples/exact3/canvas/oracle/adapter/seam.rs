use port_canvas::ffi;

fn payload(buf: &[u8], n: u32) -> Result<&[u8], String> {
    assert!(n > 0);
    let bytes = &buf[1..n as usize];
    if buf[0] == 0 {
        Ok(bytes)
    } else {
        Err(String::from_utf8(bytes.to_vec()).unwrap())
    }
}

/// Decode one list.
pub fn base64_decode(text: &str) -> Result<Vec<u8>, String> {
    let mut dst = vec![0; text.len() + 64];
    let n = ffi::canvas_base64_decode(text.as_bytes(), &mut dst).unwrap();
    payload(&dst, n).map(<[u8]>::to_vec)
}

fn word(src: &mut &[u8]) -> u32 {
    u32::from_le_bytes(src.split_off(..4).unwrap().try_into().unwrap())
}

fn bytes(src: &mut &[u8], n: u32) -> Vec<u8> {
    src.split_off(..n as usize).unwrap().to_vec()
}

fn array(src: &mut &[u8]) -> Vec<Vec<u8>> {
    (0..word(src))
        .map(|_| {
            let n = word(src);
            bytes(src, n)
        })
        .collect()
}

/// Decode the seam reply.
pub fn reply(json: &str) -> Result<SeamReply, String> {
    let mut dst = vec![0; json.len() * 4 + 64];
    let mut tmp = vec![0; dst.len()];
    let n = ffi::canvas_reply(json.as_bytes(), &mut tmp, &mut dst).unwrap();
    let mut src = payload(&dst, n)?;
    let frame = *src.split_off_first().unwrap() != 0;
    let size = word(&mut src);
    let error = (size != u32::MAX).then(|| String::from_utf8(bytes(&mut src, size)).unwrap());
    let lists = array(&mut src);
    let notes = array(&mut src)
        .into_iter()
        .map(|s| String::from_utf8(s).unwrap())
        .collect();
    assert!(src.is_empty());
    Ok(SeamReply {
        lists,
        frame,
        error,
        notes,
    })
}
