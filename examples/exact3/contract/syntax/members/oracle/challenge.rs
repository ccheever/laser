// Linked to the generated test bindings. The unaltered pass alone records
// successful calls. A second pass changes one binding result per public call.
#[derive(Default)]
struct Trace {
    calls: std::collections::BTreeSet<String>,
    probes: std::collections::BTreeMap<String, usize>,
    target: Option<(String, usize)>,
}
std::thread_local! {
    static TRACE: std::cell::RefCell<Option<Trace>> = const { std::cell::RefCell::new(None) };
}
pub fn begin_trace() {
    TRACE.with_borrow_mut(|trace| *trace = Some(Trace::default()));
}
pub fn end_trace() -> (Vec<String>, Vec<String>) {
    let trace = TRACE.with_borrow_mut(|t| t.take().unwrap());
    assert!(trace.target.is_none());
    let counts = trace
        .probes
        .into_iter()
        .map(|(k, n)| format!("{k}\t{n}"))
        .collect();
    (trace.calls.into_iter().collect(), counts)
}
fn observe(key: impl FnOnce() -> String) -> bool {
    TRACE.with_borrow_mut(|t| {
        let Some(trace) = t else { return false };
        let key = key();
        if let Some((expected, hits)) = &mut trace.target {
            if key == *expected {
                *hits += 1;
                return true;
            }
        } else {
            trace.calls.insert(key);
        }
        false
    })
}
pub fn challenge<T>(key: &str, f: impl FnOnce() -> T) -> T {
    TRACE.with_borrow_mut(|t| {
        assert!(
            t.as_mut()
                .unwrap()
                .target
                .replace((key.into(), 0))
                .is_none()
        );
    });
    let value = f();
    TRACE.with_borrow_mut(|t| {
        let trace = t.as_mut().unwrap();
        let (name, hits) = trace.target.take().unwrap();
        assert_eq!(hits, 1, "expected one successful K call for {key}");
        *trace.probes.entry(name).or_default() += 1;
    });
    value
}
fn replace_text(dst: &mut [u8], n: &mut u32, a: &[u8], b: &[u8]) {
    let alt = if *n as usize == a.len() && dst.starts_with(a) {
        b
    } else {
        a
    };
    dst[..alt.len()].copy_from_slice(alt);
    *n = alt.len().try_into().unwrap();
}
