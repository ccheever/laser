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
    if text.len() > PART {
        return base64_parts(text);
    }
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
    if json.len() > PART {
        return reply_parts(json);
    }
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

// No scratch allocation depends on the total field length.
const PART: usize = 16384;
fn base64_parts(text: &str) -> Result<Vec<u8>, String> {
    let mut out = vec![];
    let mut carry = [0; 2];
    let mut dst = vec![0; PART + 64];
    let mut chunks = text.as_bytes().chunks(PART).peekable();
    while let Some(part) = chunks.next() {
        let n = ffi::canvas_b64_part(part, chunks.peek().is_none(), &mut carry, &mut dst).unwrap();
        out.extend_from_slice(payload(&dst, n)?);
    }
    Ok(out)
}

fn reply_parts(json: &str) -> Result<SeamReply, String> {
    let mut out = SeamReply::default();
    let mut state = [0; 4];
    let mut dst = vec![0; PART * 4 + 64];
    let mut offset = 0;
    let mut field = Vec::new();
    let mut key = Vec::new();
    let mut encoded = Vec::new();
    loop {
        let end = json.len().min(offset + PART);
        let event = ffi::canvas_reply_part(
            &json.as_bytes()[offset..end],
            &key[..key.len().min(6)],
            offset as u64,
            end == json.len(),
            &mut state,
            &mut dst,
        )
        .unwrap();
        offset += state[1] as usize;
        let bytes = &dst[..state[2] as usize];
        if (2..=6).contains(&event) {
            field.extend_from_slice(bytes);
        }
        match event {
            1 => {}
            2 => {}
            3 => key = std::mem::take(&mut field),
            4 => out.error = Some(String::from_utf8(std::mem::take(&mut field)).unwrap()),
            5 => encoded.push(String::from_utf8(std::mem::take(&mut field)).unwrap()),
            6 => out
                .notes
                .push(String::from_utf8(std::mem::take(&mut field)).unwrap()),
            7 => {
                // The upstream reader parses the whole array before decoding
                // any list, so a syntax error takes precedence.
                for text in encoded.drain(..) {
                    out.lists.push(base64_decode(&text)?);
                }
            }
            8 => return Err(String::from_utf8(bytes[1..].to_vec()).unwrap()),
            9 => return Ok(out),
            10 => out.error = None,
            11 => out.lists.clear(),
            12 => out.notes.clear(),
            13 => {}
            14 => out.frame = true,
            15 => out.frame = false,
            16 => {
                let mut error = bytes.to_vec();
                error.extend_from_slice(&key);
                error.push(b'`');
                return Err(String::from_utf8(error).unwrap());
            }
            _ => unreachable!("invalid reply event"),
        }
    }
}
