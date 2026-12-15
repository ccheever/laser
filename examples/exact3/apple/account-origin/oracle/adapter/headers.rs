pub fn encode_headers(headers: &[(String, String)]) -> Vec<u8> {
    if headers
        .iter()
        .any(|(k, v)| k.len().max(v.len()) > u32::MAX as usize - 4)
    {
        return wide_encode_headers(headers);
    }
    let mut bytes = Vec::new();
    for (name, value) in headers {
        for field in [name, value] {
            let pos = bytes.len();
            bytes.resize(pos + 4 + field.len(), 0);
            let n = crate::k::ao_encode(field.as_bytes(), &mut bytes[pos..]).unwrap();
            assert_eq!(n as usize, bytes.len() - pos);
        }
    }
    bytes
}

pub fn decode_headers(bytes: &[u8]) -> Option<Vec<(String, String)>> {
    if bytes.len() > u32::MAX as usize {
        return wide_decode_headers(bytes);
    }
    let mut spans = vec![0; (bytes.len() / 4).min(16)];
    let n = loop {
        let n = crate::k::ao_decode(bytes, &mut spans).unwrap();
        if n != -2 {
            break n;
        }
        spans.resize(spans.len() * 2, 0);
    };
    let text = |span: u64| {
        String::from_utf8(bytes[span as u32 as usize..(span >> 32) as usize].to_vec()).unwrap()
    };
    Some(
        spans[..usize::try_from(n).ok()?]
            .chunks_exact(2)
            .map(|p| (text(p[0]), text(p[1])))
            .collect(),
    )
}
