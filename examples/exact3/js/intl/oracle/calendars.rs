use exact_js_intl_catalogue::*;
fn main() {
    let bytes = std::fs::read(std::env::var("INTL_ASSET").unwrap()).unwrap();
    let mut c = IntlCatalogue::from_postcard(&bytes).unwrap();
    use StyleLength::*;
    for ca in [
        "buddhist",
        "chinese",
        "coptic",
        "dangi",
        "ethioaa",
        "ethiopic",
        "hebrew",
        "indian",
        "islamic",
        "islamic-civil",
        "islamic-tbla",
        "islamic-umalqura",
        "japanese",
        "persian",
        "roc",
    ] {
        for language in ["en", "fr", "ja", "zh", "ar", "hi", "he", "fa", "ko", "th"] {
            let tag = format!("{language}-u-ca-{ca}");
            for d in [Full, Long, Medium, Short] {
                let o = DateTimeOptions {
                    date_style: Some(d),
                    ..Default::default()
                };
                for epoch in [
                    0,
                    -1,
                    951782400000,
                    1556582400000,
                    1556668800000,
                    1707523200000,
                    1711929600000,
                    1735689600000,
                    4102444800000,
                    7258118400000,
                    -2524521600000,
                    -62167219200000,
                    -80000000000000,
                    -125000000000000,
                ] {
                    println!(
                        "{ca} {language} {d:?} {epoch} {:?}",
                        c.format_datetime(&tag, &o, epoch)
                    );
                }
            }
        }
    }
}
