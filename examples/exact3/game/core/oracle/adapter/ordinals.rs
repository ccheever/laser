
impl Staging<'_> {
    #[track_caller]
    fn check_ordinal(&self, k: u32, row: bool) {
        let mut bytes=[0u8;72];
        let n=crate::gc::gc_staging_bounds(self.count,k,row,&mut bytes).unwrap();
        if n==0 { return; }
        let text=std::str::from_utf8(&bytes[..n as usize]).unwrap();
        if row {
            // Store's literal assertion has a &'static str payload. K
            // emits the same row text for every batch and ordinal.
            static MESSAGE: std::sync::OnceLock<Box<str>> = std::sync::OnceLock::new();
            let borrowed: &'static str=MESSAGE.get_or_init(||text.into());
            std::panic::panic_any(borrowed);
        }
        std::panic::panic_any(text.to_owned());
    }
}
