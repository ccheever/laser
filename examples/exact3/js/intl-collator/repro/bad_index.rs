// Run in the unmodified pack example workspace populated by check.sh.
use exact_js_intl_collator::{CollatorCatalogue, CollatorOptions};
fn main() {
    let mut blob = std::fs::read("all.blob").unwrap();
    // Offset of the CollationRootV1 u16 index byte count in the pinned asset.
    assert_eq!(&blob[46911..46913], &[0xf4, 0x3b]);
    blob[46911] = 0xf3;
    let mut c = CollatorCatalogue::from_postcard(&blob).unwrap();
    let err = c.compare("en", &CollatorOptions::default(), "a", "b").unwrap_err();
    assert_eq!((c.cache_len(), c.formatter_builds()), (0, 0));
    println!("{err}");
}
