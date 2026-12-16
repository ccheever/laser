pub(crate) fn name(domain: u32, tag: u32) -> &'static str {
    let span = pt::pt_name(domain, tag).unwrap();
    let start = span as u32 as usize;
    &NAMES[start..start + (span >> 32) as usize]
}
impl ErrorPhase {
    pub fn as_str(self) -> &'static str {
        name(1, self as u32)
    }
}
