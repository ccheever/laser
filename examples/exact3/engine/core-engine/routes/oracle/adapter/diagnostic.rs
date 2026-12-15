#[cfg(feature = "development")]
std::thread_local! {
    static LAST_ROUTER_REFUSAL: core::cell::RefCell<([u32;1],String)> =
        const {core::cell::RefCell::new(([0],String::new()))};
}
#[cfg(feature = "development")]
fn diagnostic(op: u32, value: Option<String>) -> Option<String> {
    LAST_ROUTER_REFUSAL.with(|cell| {
        let mut slot = cell.borrow_mut();
        let reply = k::ce_routes_diagnostic(op, value.is_some(), &mut slot.0).unwrap();
        let prior = core::mem::replace(&mut slot.1, value.unwrap_or_default());
        (reply == 1).then_some(prior)
    })
}
#[cfg(feature = "development")]
pub(super) fn take_router_refusal() -> Option<String> {
    diagnostic(2, None)
}
#[cfg(feature = "development")]
fn clear_router_refusal() {
    diagnostic(0, None);
}
#[cfg(feature = "development")]
fn set_router_refusal(plan: &Plan, router: Option<exact_route::Router>) {
    let value = router.and_then(|r| {
        let top = exact_route::top(&r)?;
        let url = top.location();
        let err = canonical::canonical_url(plan, Some(&url))
            .err()?
            .to_string();
        let render = |dst: &mut [u8]| {
            k::ce_routes_refusal(url.as_bytes(), top.name.as_bytes(), err.as_bytes(), dst).unwrap()
        };
        let mut dst = vec![0; render(&mut []) as usize];
        assert_eq!(render(&mut dst), dst.len() as u64);
        Some(String::from_utf8(dst).unwrap())
    });
    diagnostic(1, value);
}
