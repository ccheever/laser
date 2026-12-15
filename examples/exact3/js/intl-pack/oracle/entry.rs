use exact_js_intl_pack::*;
fn main() {
    let tags = ["en-US"];
    let filter = PackFilter {
        locales: Some(&tags),
        calendars: None,
    };
    for result in [pack_base(&filter), pack_collator(Some(&tags))] {
        let bytes = result.unwrap();
        println!(
            "{} {:x}",
            bytes.len(),
            bytes
                .iter()
                .fold(0u64, |acc, &b| acc.wrapping_mul(257).wrapping_add(b.into()))
        );
    }
}
