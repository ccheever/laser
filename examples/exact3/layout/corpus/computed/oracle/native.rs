fn poison(name: &str) -> bool {
    static WHICH: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    WHICH.get_or_init(|| std::env::args().nth(1).unwrap_or_default()) == name
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "mock") {
        println!("ready");
        let mut lines = std::io::stdin().lines();
        if lines.next().is_some() {
            println!(r#"[[["block",null]]]"#);
        }
        if lines.next().is_some() {
            println!("invalid");
        }
        let _ = lines.next();
        return;
    }
    observe::adapter_cases(args.first().map_or("", String::as_str), args.len() > 1);
    if !args.is_empty() {
        return;
    }
    let mut pipe_cases = 0;
    {
        let doc = document::Node::default();
        let mut stock = original_pipe::Browser::start().unwrap();
        let mut adapted = adapted_pipe::Browser::start().unwrap();
        for _ in 0..3 {
            let expected = stock.computed(&[&doc], &["display", "width"]);
            assert_eq!(adapted.computed(&[&doc], &["display", "width"]), expected);
            pipe_cases += 1;
        }
    }
    let original = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        if !p.to_string().contains("no decimal states")
            && !p.to_string().contains("index out of bounds")
        {
            original(p);
        }
    }));
    let pages = observe::page_cases();
    let requests = observe::document_requests();
    let stream_bytes = computed::stream_size();
    let counts = observe::style_cases();
    let numbers = computed::lc_style_numbers();
    let v = computed::lc_grammar();
    assert!(v.iter().all(|&n| n > 0));
    println!(
        "{}",
        serde_json::json!({"document_requests":requests,"stream_bytes":stream_bytes,"page_cases":pages,"paged_agree":v[0]+v[1],"paged_expand":v[2]+v[3],"pipe_cases":pipe_cases,"declaration_maps":v[0]+v[1],"agree_no_yes":v[0..2],"expand_panic_ok":v[2..4],
        "browser_panic_ok":v[4..6],"measurements_per_kind":v[6],"suffix_invalid_valid":v[7..],
        "line_heights":numbers[0]+numbers[1],"ratios_panic_ok":numbers[0..2],"decimal_panic_ok":numbers[2..],"sample_documents":counts[0],"threshold_documents":counts[1],"generated_nodes":counts[2],
        "percentage_fields":counts[3]})
    );
}
