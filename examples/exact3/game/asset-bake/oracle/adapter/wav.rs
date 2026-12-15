pub fn decode(bytes: &[u8]) -> Result<Sound, String> {
    let mut info = [0; 4];
    let mut text = [0; 128];
    let mut samples = Vec::new();
    loop {
        match ab_bridge::ab_wav_decode(bytes, &mut info, &mut samples, &mut text).unwrap() {
            0 => return Ok(Sound {
                rate: info[0],
                channels: info[1] as u8,
                samples: samples.into_iter().map(|v| v as i16).collect(),
            }),
            1 => return Err(String::from_utf8(text[..info[3] as usize].to_vec()).unwrap()),
            2 => samples.resize(info[2] as usize, 0),
            _ => unreachable!(),
        }
    }
}
