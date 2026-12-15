include!("records.rs");
include!("config_cases.rs");
include!("wire.rs");
include!("errors.rs");
use exact_auth_oauth::account_key;
fn bytes(s: &[u8]) -> String {
    format!(
        "b\"{}\"",
        s.iter().map(|b| format!("\\x{b:02x}")).collect::<String>()
    )
}
fn main() {
    records();
    config_cases();
    errors();
    wire();
    let source = include_str!("../tests/session.rs");
    let keys = source
        .split("fn assert_account_keys")
        .nth(1)
        .unwrap()
        .split("Ok(())")
        .next()
        .unwrap();
    let mut pairs = vec![];
    for pair in keys.split("key(\"").skip(1) {
        let (a, b) = pair.split_once("\", \"").unwrap();
        pairs.push((a.to_owned(), b.split('"').next().unwrap().to_owned()));
    }
    assert_eq!(pairs.len(), 3);
    pairs.extend([("".into(), "".into()), ("é\0".into(), "🗝".into())]);
    let mut seed = 42u32;
    for n in [
        1, 47, 48, 55, 56, 57, 59, 60, 61, 63, 64, 111, 112, 255, 256,
    ] {
        let mut random = || {
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    char::from(b'a' + (seed >> 27) as u8)
                })
                .collect::<String>()
        };
        pairs.push((random(), String::new()));
        pairs.push((String::new(), random()));
    }
    for (i, (a, b)) in pairs.iter().enumerate() {
        println!("pub fn test_oa_key_{i}() -> bool:\n  facets no_gc, fuel\n  var dst: FixedArray[u8,64]=fixed_new()\n  if not oa_account_key(issuer: {},subject: {},edit dst: dst.as_mut_slice()): return false\n  return dst.as_slice().eq_at(0,b\"{}\")",bytes(a.as_bytes()),bytes(b.as_bytes()),account_key(a,b));
    }
}
