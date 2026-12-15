mod lc {
    include!(concat!(env!("LC_LIB"), "/computed.rs"));
}
fn main() {
    assert!(
        adapter::agree("2.015625px", "2.01562px"),
        "agreement bypass"
    );
    let v = computed::lc_grammar();
    assert!(v.iter().all(|&n| n > 0));
    println!(
        "{}",
        serde_json::json!({"agree_no_yes":v[0..2],"expand_panic_ok":v[2..4],"browser_panic_ok":v[4..6],"measurements_per_kind":v[6],"suffix_invalid_valid":v[7..]})
    );
}
