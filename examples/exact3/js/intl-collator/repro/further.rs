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
    let mut cases = 0;
    let groups: &[&[&str]] = &[
        &[
            "A",
            "a",
            "À",
            "a\u{301}",
            "Ä",
            "a\u{328}\u{308}",
            "ä\u{328}",
            "å",
            "a\u{30a}",
            "Aa",
            "aA",
            "æ",
            "ae",
            "Ａ",
            "ᵃ",
            "Ⓐ",
            "ª",
            "ᴬ",
        ],
        &[
            "ss", "sS", "Ss", "SS", "ẞ", "ß", "ſs", "sz", "sZ", "Sz", "SZ", "ś", "ש",
        ],
        &[
            "ch",
            "cH",
            "Ch",
            "CH",
            "č",
            "cz",
            "ca",
            "c-H",
            "c h",
            "c_h",
            "ĉ",
            "c\u{34f}h",
        ],
        &[
            "a-b",
            "a–b",
            "a b",
            "a\u{a0}b",
            "a,b",
            "a.b",
            "a🪪b",
            "ab",
            "a\u{200d}b",
            "a\u{301}b",
            "a-\u{301}b",
            "a\u{fffe}b",
        ],
        &[
            "い", "ゐ", "イ", "ィ", "ヰ", "ｨ", "あい", "あぃ", "アイ", "ぁい", "あー", "アー",
            "アア", "ああ", "あゝ", "あゞ", "あ々",
        ],
        &[
            "中", "一", "二", "三", "亜", "亞", "亚", "七", "人", "ア", "あ", "Ａ", "々", "𠀀",
            "丂", "神", "神",
        ],
        &[
            "가",
            "각",
            "ㄱ",
            "ᄀ",
            "가",
            "각",
            "ㄲ",
            "나",
            "カ",
            "か",
            "ｶ",
            "㋕",
            "が",
            "が",
            "ガ",
            "ｶﾞ",
        ],
        &[
            "i",
            "İ",
            "I",
            "ı",
            "i\u{307}",
            "i\u{301}",
            "i\u{307}\u{301}",
            "i\u{327}\u{307}\u{301}",
            "ί",
            "î",
            "ĳ",
            "ij",
            "IJ",
            "İJ",
        ],
        &[
            "0", "1", "2", "09", "9", "١", "٢", "０", "０１", "Ⅱ", "①", "②", "ᆞ", "Ⅹ", "十", "๒",
        ],
        &[
            "☀",
            "☀️",
            "😀",
            "😁",
            "👩🏻",
            "👩",
            "👩‍💻",
            "👨",
            "👪",
            "👨‍👩‍👧",
            "👩‍👩‍👧",
            "🏳️‍🌈",
            "🚀",
        ],
    ];
    for tag in [
        "en",
        "en-u-co-emoji",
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
        "en-US-u-kf-upper",
        "ja-u-co-unihan",
        "zh-u-co-zhuyin",
        "zh",
        "en-u-kn",
        "vi",
        "cs",
        "fi",
        "ru",
        "es",
        "el",
        "bn",
        "ka",
    ] {
        let start = bad;
        for group in groups {
            for (i, &a) in group.iter().enumerate() {
                for &b in &group[..i] {
                    let x = r.compare(tag, &CollatorOptions::default(), a, b);
                    let y = k.compare(tag, &port::CollatorOptions::default(), a, b);
                    if x != y {
                        if bad - start < 60 {
                            println!("{tag} {a:?} {b:?} {x:?} {y:?}");
                        }
                        bad += 1;
                    }
                    cases += 1;
                }
            }
        }
        if bad > start {
            println!("{tag}: {} differences", bad - start);
        }
    }
    println!("cases {cases}, differences {bad}");
}
