pub(crate) fn name(domain: u32, tag: u32) -> &'static str {
    use std::sync::OnceLock;
    static NAMES: [[OnceLock<String>; 25]; 3] = [const { [const { OnceLock::new() }; 25] }; 3];
    NAMES[domain as usize][tag as usize].get_or_init(|| {
        let mut bytes = vec![0; 64];
        let n = pt::pt_name(domain, tag, &mut bytes).unwrap();
        assert_ne!(n, 0);
        bytes.truncate(usize::try_from(n).unwrap());
        String::from_utf8(bytes).unwrap()
    })
}
impl ErrorPhase {
    pub fn as_str(self) -> &'static str {
        name(1, self as u32)
    }
}
