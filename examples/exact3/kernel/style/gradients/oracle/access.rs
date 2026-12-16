thread_local! {
    static GRADIENT_CALLS:std::cell::RefCell<Option<Vec<u8>>>=const{std::cell::RefCell::new(None)};
}
pub fn ks_collect(on: bool) -> Vec<u8> {
    GRADIENT_CALLS.with(|p| p.replace(on.then(Vec::new)).unwrap_or_default())
}
pub fn ks_observe(s: &str, c: Option<ColorValue>) -> Option<ColorValue> {
    GRADIENT_CALLS.with(|p| {
        if let Some(v) = p.borrow_mut().as_mut() {
            v.extend_from_slice(&(u32::try_from(s.len()).unwrap()).to_le_bytes());
            v.extend_from_slice(
                &(match c {
                    None => 0u32,
                    Some(ColorValue::Profiled(_)) => 2,
                    _ => 1,
                })
                .to_le_bytes(),
            );
            v.extend_from_slice(s.as_bytes());
        }
    });
    c
}
