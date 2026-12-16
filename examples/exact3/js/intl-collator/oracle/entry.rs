use exact_js_intl_collator::*;
fn main() {
    let options = CollatorOptions::default();
    println!("{options:?}");
    let bytes = std::fs::read(env!("K_BLOB")).unwrap();
    let mut catalogue = match CollatorCatalogue::from_postcard(&bytes) {
        Ok(c) => c,
        Err(err) => {
            println!("{err}");
            return;
        }
    };
    let (tag, a, b) = match std::env::var("ENTRY_CASE").as_deref() {
        Ok("1") => ("co-b-true-İ", "b", "a"),
        Ok("2") => ("zh-Hant", "Ế", "Ế\u{31c}"),
        Ok("3") => ("en-0-ab-p-cd", "a2", "a10"),
        Ok("4") => ("en-Q-cd-1-ab", "a2", "a10"),
        Ok("5") => ("en-2-ab-r-cd", "a2", "a10"),
        Ok("6") => ("en-3-jM-s-h4", "a2", "a10"),
        Ok("7") => ("en-4-ab-t-de", "a2", "a10"),
        Ok("8") => ("en-u-kn-5-ab", "a2", "a10"),
        Ok("9") => ("en-6-ab-V-cd", "a2", "a10"),
        Ok("10") => ("en-w-cd-7-ab", "a2", "a10"),
        Ok("11") => ("es-8-99qg-x-5V-2r5c", "a2", "a10"),
        Ok("12") => ("en-Y-cd-9-ab", "a2", "a10"),
        _ => ("en-US", "a", "b"),
    };
    println!("{tag} {:?}", catalogue.compare(tag, &options, a, b));
    println!("{} {}", catalogue.cache_len(), catalogue.formatter_builds());
    let bad = if tag.contains("-x-") {
        "en-3-ab-3-cd"
    } else {
        "zh-9-2Qg-Y"
    };
    println!("{:?}", catalogue.compare(bad, &options, a, b));
}
