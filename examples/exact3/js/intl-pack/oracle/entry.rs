use exact_js_intl_pack::*;
fn main() {
    let tags = match std::env::var("ENTRY_CASE").as_deref() {
        Ok("1") => ["co-b-true-İ"],
        Ok("2") => ["zh-Hant"],
        Ok("3") => ["en-0-ab-p-cd"],
        Ok("4") => ["en-Q-cd-1-ab"],
        Ok("5") => ["en-2-ab-r-cd"],
        Ok("6") => ["en-3-jM-s-h4"],
        Ok("7") => ["en-4-ab-t-de"],
        Ok("8") => ["en-u-kn-5-ab"],
        Ok("9") => ["en-6-ab-V-cd"],
        Ok("10") => ["en-w-cd-7-ab"],
        Ok("11") => ["es-8-99qg-x-5V-2r5c"],
        Ok("12") => ["en-Y-cd-9-ab"],
        _ => ["en-US"],
    };
    println!("{tags:?}");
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
    let invalid = [format!("{}-s-aa-s-bb", tags[0])];
    let duplicate = if tags[0].contains("-x-") {
        "en-8-ab-8-cd"
    } else {
        &invalid[0]
    };
    let rejected = [duplicate];
    let rejected = Some(rejected.as_slice());
    let filter = PackFilter {
        locales: rejected,
        calendars: None,
    };
    println!(
        "{:?} {:?}",
        pack_base(&filter).err(),
        pack_collator(rejected).err()
    );
}
