fn poison(name: &str) -> bool {
    static WHICH: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    WHICH.get_or_init(|| std::env::args().nth(1).unwrap_or_default()) == name
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    observe::adapter_cases(args.first().map_or("", String::as_str), args.len() > 1);
    if !args.is_empty() {
        return;
    }
    let original = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        if !p.to_string().contains("no decimal states")
            && !p.to_string().contains("index out of bounds")
        {
            original(p);
        }
    }));
    let counts = observe::style_cases();
    let numbers = computed::lc_style_numbers();
    let v = computed::lc_grammar();
    assert!(v.iter().all(|&n| n > 0));
    println!(
        "{}",
        serde_json::json!({"agree_no_yes":v[0..2],"expand_panic_ok":v[2..4],
        "browser_panic_ok":v[4..6],"measurements_per_kind":v[6],"suffix_invalid_valid":v[7..],
        "ratios_panic_ok":numbers[0..2],"decimal_panic_ok":numbers[2..],"sample_documents":counts[0],"threshold_documents":counts[1],"generated_nodes":counts[2],
        "percentage_fields":counts[3]})
    );
}
