pub fn encode_headers(headers: &[(String, String)]) -> Vec<u8> {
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
    let mut spans = vec![0; bytes.len() / 4];
    let n = crate::k::ao_decode(bytes, &mut spans).unwrap();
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
