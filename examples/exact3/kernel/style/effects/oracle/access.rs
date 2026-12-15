#[doc(hidden)]
pub fn ks_velocity(s: &str) -> Result<Vec2, StyleValueError> {
    space::velocity(s)
}
thread_local! {static FX_CALLS:std::cell::RefCell<Option<Vec<(String,Option<ColorValue>)>>>=const{std::cell::RefCell::new(None)};}
#[doc(hidden)]
pub fn fx_observe(word: &str, value: Option<ColorValue>) -> Option<ColorValue> {
    FX_CALLS.with(|trace| {
        if let Some(v) = trace.borrow_mut().as_mut() {
            v.push((word.into(), value))
        }
    });
    value
}
#[doc(hidden)]
pub fn fx_listen() {
    FX_CALLS.with(|c| {
        c.replace(Some(Vec::new()));
    });
}
#[doc(hidden)]
pub fn fx_calls() -> Vec<(String, Option<ColorValue>)> {
    FX_CALLS.with(|c| c.take().unwrap())
}
