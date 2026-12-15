use super::*;
use crate::formats::{FIELDS, record, records};
pub fn run() {
    let test = include_str!("formats.rs");
    assert!(test.contains("assert_eq!(records([]), None)"));
    println!(
        "record\tcl_locales_is(s: CL_FORMATS_FIELDS, word: {})",
        lit(FIELDS.join("\0"))
    );
    for tag in [
        "",
        "en",
        "en-US",
        "en-GB",
        "ber-Tfng-MA",
        "kok-Deva-IN",
        "aaa",
        "zZ",
        "zu-Za",
        "az-Latn-AZ-u-",
        "unknown",
        "-x",
        "AR-eg",
        "ar-EG-x",
        "de-CH-u-nu-arab",
        "de-CH-U-nu-latn",
        "zh-Hant-HK",
        "zh-hant-hk-variant-long",
        "hi-IN",
        "fr-CA",
        "fa",
        "es-419",
        "x-漢",
        "ar--u-",
        "EN-us-u-xx",
        "en-GB-x-test",
        "z",
        "zzz",
    ] {
        println!(
            "record\tcl_locales_test_format(tag: {}, expected: {})",
            lit(tag),
            lit(record(tag))
        );
    }
    for tags in [
        vec![],
        vec!["en"],
        vec!["en-US", "xx"],
        vec!["fr"],
        vec!["en", "ja", "de-CH"],
        vec!["de-CH", "fr", "de-CH"],
    ] {
        let mut ends = vec![];
        let mut input = String::new();
        for tag in &tags {
            input.push_str(tag);
            ends.extend((input.len() as u32).to_le_bytes());
        }
        let mut offsets = vec![];
        let mut result = String::new();
        for row in records(tags).unwrap_or_default() {
            result.push_str(&row);
            offsets.extend((result.len() as u32).to_le_bytes());
        }
        println!(
            "records\tcl_locales_test_formats(tags: {}, indices: {}, expected: {}, offsets: {})",
            lit(input),
            lit(ends),
            lit(result),
            lit(offsets)
        );
    }
}
