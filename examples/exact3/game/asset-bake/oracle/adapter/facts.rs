pub fn wav_facts(bytes: &[u8]) -> Result<WavFacts, Fault> {
    let mut info = [0;8];
    let mut samples = Vec::new();
    let mut msg=[0;128];
    loop {
        match ab_bridge::ab_wav_facts(bytes, &mut info, &mut samples, &mut msg).unwrap() {
            0 => return Ok(WavFacts {
                rate:info[0], channels:info[1] as u8, frames:info[2] as usize,
                duration_seconds:f32::from_bits(info[4]), peak:f32::from_bits(info[5]),
                full_scale_samples:info[6] as usize, loop_seam_delta:f32::from_bits(info[7])
            }),
            1 => return Err(model_error(4,&msg[..info[3] as usize],0.)),
            2 => samples.resize(info[2] as usize,0),
            _ => unreachable!()
        }
    }
}
