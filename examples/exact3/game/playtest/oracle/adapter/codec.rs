pub fn base64_encode(input: &[u8]) -> String {
    let mut dst = vec![0; input.len().div_ceil(3) * 4];
    let len = pt::base_encode64(input, &mut dst).unwrap();
    assert_eq!(len as usize, dst.len());
    String::from_utf8(dst).unwrap()
}

pub fn base64_decode(input: &str) -> Result<Vec<u8>, PlaytestError> {
    let mut dst = vec![0; input.len() / 4 * 3];
    let n = pt::pt_decode64(input.as_bytes(), &mut dst).unwrap();
    let msg = match n {
        -2 => "invalid base64 length",
        -3 => "invalid base64 character",
        -4 => "invalid base64 padding",
        _ => {
            dst.truncate(usize::try_from(n).unwrap());
            return Ok(dst);
        }
    };
    Err(PlaytestError::InputRefused(msg.into()))
}
