// Materialize immutable Rust ABI values from K only. All inputs sharing
// one key must have exactly the same ordered answer from K.
include!(concat!(env!("TMPDIR"), "/projection/projection.rs"));

fn main() {
    let version = (0..)
        .map(|i| tt_unicode_version_byte(i).unwrap())
        .take_while(|&b| b != u32::MAX)
        .map(|b| u8::try_from(b).unwrap())
        .collect::<Vec<_>>();
    println!(
        "pub const UNICODE_VERSION: &str = {:?};",
        String::from_utf8(version).unwrap()
    );
    let mut lists = std::collections::BTreeMap::new();
    for cp in (0..0x110000).filter(|&cp| char::from_u32(cp).is_some()) {
        let key = tt_static_key(cp).unwrap();
        let tags =
            (0..tt_script_extensions_len(cp).unwrap()).map(|i| tt_script_extension(cp, i).unwrap());
        let list = lists
            .entry(key)
            .or_insert_with(|| tags.clone().collect::<Vec<_>>());
        assert!(tags.eq(list.iter().copied()));
    }
    println!("static EXTENSIONS: &[&[Script]] = &[");
    for key in 0..=*lists.keys().last().unwrap() {
        print!("&[");
        if let Some(tags) = lists.get(&key) {
            for tag in tags {
                print!("SCRIPT_VALUES[{tag}],");
            }
        }
        println!("],");
    }
    println!("];");
}
