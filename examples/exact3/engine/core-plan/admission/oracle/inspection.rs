include!("abi/admission.rs");
// The extracted loop is the original inspect_selected route census.
struct Route {
    pattern: usize,
}
struct Plan<'a> {
    routes: [Route; 1],
    value: &'a str,
}
impl Plan<'_> {
    fn str(&self, _: usize) -> &str {
        self.value
    }
}
fn original(value: &str) -> u64 {
    let p = Plan {
        routes: [Route { pattern: 0 }],
        value,
    };
    let mut counts = exact_core_plan::Admission::default();
    let mut mapped = |key, n| counts.count(key, n, true);
    include!("route.rs");
    let get = |key: &str| counts.used.get(key).copied().unwrap_or_default() as u64;
    get("routes.pattern.literal") | (get("routes.pattern.parameter") << 32)
}

fn main() {
    let segments = [
        "/", "//", ":", ":id", "", "name", ":👋", "x/::", "a:b", "\0", "\n", "漢",
    ];
    let mut state = 0x582d11_u32;
    let mut total = 0;
    for i in 0..1_000_000 {
        let mut text = String::new();
        for _ in 0..i % 13 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            text.push_str(segments[(state >> 16) as usize % segments.len()]);
        }
        let expected = original(&text);
        assert_eq!(
            ffi::cp_admission_segments(text.as_bytes()).unwrap(),
            expected,
            "{text:?}"
        );
        if i < 48 {
            let hex = text
                .as_bytes()
                .iter()
                .map(|b| format!("\\x{b:02x}"))
                .collect::<String>();
            println!("cp_admission_segments(b\"{hex}\")=={expected}");
        }
        total += 1;
    }
    eprintln!("{total}");
}
