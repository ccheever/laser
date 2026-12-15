use super::haptics::{frame, k, take};
#[derive(Debug, Default)]
pub(super) struct Validation {
    pub(super) audio: bool,
    pub(super) waveforms: Vec<String>,
}
pub(super) fn validate(bytes: &[u8]) -> Result<Validation, String> {
    let v = frame(|dst| k::at_ahap_validate(bytes, dst));
    if v[0] == 2 {
        return Err(String::from_utf8(v[1..].to_vec()).unwrap());
    }
    let mut data = &v[1..];
    let mut waveforms = Vec::new();
    while !data.is_empty() {
        waveforms.push(String::from_utf8(take(&mut data).to_vec()).unwrap());
    }
    Ok(Validation {
        audio: v[0] == 1,
        waveforms,
    })
}
