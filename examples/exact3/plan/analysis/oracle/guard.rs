// Wrap each public entry from outside its body so an early return cannot
// skip the check. Each thread must complete an analysis ABI call.
std::thread_local! {
    static CALLS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    #[cfg(pa_probe)]
    static PROBED: std::cell::RefCell<std::collections::BTreeSet<&'static str>>
        = const { std::cell::RefCell::new(std::collections::BTreeSet::new()) };
    #[cfg(pa_probe)]
    static CHALLENGE: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

// Replace one completed ABI answer with a different, decodable answer.
// Skip intermediate conversions (e.g. packing the page before a query).
#[cfg(pa_probe)]
fn poison(op: u32, d: &mut Vec<u8>) {
    let Some(entry) = CHALLENGE.get() else { return };
    let (module, method) = entry.split_once("::").unwrap();
    let method = method.split_once(':').unwrap().0;
    let keyword = |a: &str, b: &str| {
        let v = exact_plan::Value::str(a).to_bytes();
        if *d == v {
            exact_plan::Value::str(b).to_bytes()
        } else {
            v
        }
    };
    match (module, method) {
        ("page", "bits" | "from_bits" | "default") => d[0] ^= 1,
        ("page", _) if op == 1 => return,
        ("page", "gpu_tier") => *d = keyword("high", "mid"),
        ("page", "navigation_type") => *d = keyword("navigate", "reload"),
        ("page", "visibility_state") => *d = keyword("visible", "hidden"),
        ("viewport", "keyword" | "color_scheme") => *d = keyword("dark", "light"),
        ("viewport", "from_keyword") | (_, "surface_name") => {
            *d = if read_word(d) == u32::MAX {
                0u32
            } else {
                u32::MAX
            }
            .to_le_bytes()
            .to_vec();
        }
        ("viewport", "sized" | "default") => d[37] ^= 1,
        ("viewport", "even_segments") | (_, "answer" | "decode" | "decode_published") => {
            *d = if d == b"\x01!" {
                vec![1, b'?']
            } else {
                vec![1, b'!']
            };
        }
        ("viewport", "field" | "validate") if op == 1 => return,
        ("viewport_reads", "holds" | "key") if op == 1 => return,
        (_, "field" | "keep_signature" | "type_zero" | "resource_placeholder") => {
            *d = if d.is_empty() { vec![3] } else { vec![] };
        }
        ("viewport_reads", "of" | "of_codes" | "default") => {
            *d = if d.is_empty() { vec![2] } else { vec![] };
        }
        ("viewport_reads", "media" | "media_for" | "comparisons_for") => {
            *d = vec![u8::from(d[0] == 0)];
        }
        (_, "device_grants") => *d = vec![u8::from(d[0] == 0)],
        (_, "row_dependencies") => d[8] ^= 1,
        (_, "refuse_analysis") => {
            *d = if d.is_empty() {
                delivery::REFUSAL.as_bytes().to_vec()
            } else {
                vec![]
            };
        }
        ("canvas_performance", "validate")
        | (_, "check" | "key" | "oversize" | "permissions_policy") => {
            d.push(b'!');
        }
        (_, "press_writes_router_at") => d[0] = u8::from(d[0] == 0),
        _ => d[0] ^= 1,
    }
    CHALLENGE.set(None);
}

fn audited<T: std::fmt::Debug>(entry: &'static str, mut body: impl FnMut() -> T) -> T {
    let mut invoke = |early: Option<T>| {
        let before = CALLS.get();
        let value = early.unwrap_or_else(&mut body);
        if CALLS.get() != before {
            Ok(value)
        } else {
            Err(value)
        }
    };
    let value = invoke(None).unwrap_or_else(|_| panic!("K bypass in {entry}"));
    #[cfg(pa_probe)]
    if CHALLENGE.get().is_none() && PROBED.with_borrow_mut(|probed| probed.insert(entry)) {
        // A second pass runs the same entry with identical inputs. A body
        // returning stock Rust after calling K would still give 'value'.
        CHALLENGE.set(Some(entry));
        let changed = invoke(None).unwrap_or_else(|_| panic!("K bypass in {entry}"));
        assert_eq!(CHALLENGE.take(), None, "no K output challenged in {entry}");
        let follows = |answer: &T| format!("{answer:?}") != format!("{value:?}");
        assert!(follows(&changed), "discarded K output in {entry}");
        // Inject a call followed by the cached correct answer. The same
        // comparison must reject it even though the call count advanced.
        let cached = invoke(None).map(|_| &value).unwrap();
        assert!(!follows(cached), "undetected discard in {entry}");
        eprintln!("REJECTED_DISCARD {entry}");
        let skipped = invoke(Some(value)).err().expect("undetected K bypass");
        eprintln!("REJECTED_BYPASS {entry}");
        return skipped;
    }
    value
}
