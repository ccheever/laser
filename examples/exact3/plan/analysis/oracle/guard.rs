// Wrap each public entry from outside its body so an early return cannot
// skip the check. Each thread must complete an analysis ABI call.
std::thread_local! {
    static CALLS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    #[cfg(pa_probe)]
    static PROBED: std::cell::RefCell<std::collections::BTreeSet<&'static str>>
        = const { std::cell::RefCell::new(std::collections::BTreeSet::new()) };
}
fn audited<T>(entry: &'static str, body: impl FnOnce() -> T) -> T {
    let mut body = Some(body);
    let mut invoke = |early: Option<T>| {
        let before = CALLS.get();
        let value = match early {
            Some(answer) => answer,
            None => body.take().unwrap()(),
        };
        if CALLS.get() != before {
            Ok(value)
        } else {
            Err(value)
        }
    };
    let value = invoke(None).unwrap_or_else(|_| panic!("K bypass in {entry}"));
    // On the first visit, inject an early return of the exact correct
    // answer into this entry. Its normal guard must reject the bypass.
    #[cfg(pa_probe)]
    if PROBED.with_borrow_mut(|probed| probed.insert(entry)) {
        let answer = invoke(Some(value)).err().expect("undetected K bypass");
        eprintln!("REJECTED_BYPASS {entry}");
        return answer;
    }
    value
}
