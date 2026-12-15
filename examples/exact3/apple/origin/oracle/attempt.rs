#[test]
fn ao_samples_attempt() {
    for why in [
        Why::Store(Refused::Store(Refusal::Busy)),
        Why::Store(Refused::Store(Refusal::Full)),
        Why::Silent,
        Why::AccountDirectory,
        Why::Envelope("a\0\0é\0".into()),
        Why::Engine("bad".into()),
    ] {
        let r = StartRefused {
            name: "notes".into(),
            path: "/".into(),
            why,
        };
        let later = r.retry() == Retry::Later;
        let busy = matches!(r.why, Why::Store(Refused::Store(Refusal::Busy)));
        let text = r.message();
        let Phase::Refused(c, retry) = Phase::from(r) else {
            panic!()
        };
        println!("AO retry {later} {busy} {}", retry as u32);
        println!(
            "AO message {} {}",
            crate::hex(text.as_bytes()),
            crate::hex(c.as_bytes_with_nul())
        );
    }
}
