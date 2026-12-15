extern crate exact_js_intl_pack;
use exact_js_intl_collator::*;
mod port {
    mod k {
        include!(env!("K_ABI"));
    }
    include!("collator.inc");
}
fn main() {
    let bytes = std::fs::read("all.blob").unwrap();
    let mut r = CollatorCatalogue::from_postcard(&bytes).unwrap();
    let mut k = port::CollatorCatalogue::from_postcard(&bytes).unwrap();
    let mut bad = 0;
    for tag in [
        "en",
        "en-u-co-search",
        "fr-CA",
        "de-u-co-phonebk",
        "de-AT",
        "sv",
        "es-u-co-trad",
        "lt",
        "hu",
        "ja",
        "th",
        "zh-Hant",
        "ko",
        "tr",
        "fr",
        "da",
        "ar",
        "zh-u-co-stroke",
        "en-!",
        "en-US-u-kf-upper",
        "ja-u-co-unihan",
        "zh-u-co-zhuyin",
    ] {
        for (a, b) in [
            ("é\u{fffe}e", "e\u{fffe}é"),
            ("éa", "ea\u{301}"),
            ("A", "a"),
            ("ā", "ä"),
            ("ä", "ae"),
            ("p", "P"),
            ("æ", "ae"),
            ("あ", "ア"),
            ("い", "イ"),
            ("🖖", "☺"),
            ("abc", "ab c"),
            ("ab c", "ab-c"),
            ("12", "1-2"),
            ("ch", "cz"),
            ("ば", "は"),
            ("z", "Ö"),
            ("儀", "仰"),
            ("一", "三"),
            ("i", "I"),
            ("i", "İ"),
            ("ư", "ù"),
            ("ch", "Ch"),
            ("o\u{308}", "z"),
            ("A\u{301}\u{323}", "A\u{323}\u{301}"),
            ("가", "가"),
            ("ก", "ข"),
            ("か", "カ"),
            ("か\u{3099}", "が"),
            ("パ", "ハ"),
            ("０", "0"),
            ("ｯ", "ッ"),
            ("ば", "パ"),
            ("中", "国"),
            ("李", "丽"),
        ] {
            let x = r.compare(tag, &CollatorOptions::default(), a, b);
            let y = k.compare(tag, &port::CollatorOptions::default(), a, b);
            if x != y {
                if bad < 64 {
                    println!("{tag} {a:?} {b:?} {x:?} {y:?}");
                }
                bad += 1;
            }
        }
    }
    println!("differences {bad}");
}
