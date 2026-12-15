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
    println!("{:?}", catalogue.compare("en-US", &options, "a", "b"));
    println!("{} {}", catalogue.cache_len(), catalogue.formatter_builds());
}
