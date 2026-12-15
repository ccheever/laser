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
        _ => ("en-US", "a", "b"),
    };
    println!("{tag} {:?}", catalogue.compare(tag, &options, a, b));
    println!("{} {}", catalogue.cache_len(), catalogue.formatter_builds());
}
