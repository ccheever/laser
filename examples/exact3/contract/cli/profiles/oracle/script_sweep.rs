// Vary named blocks, step count, whitespace, quoted text, bad words,
// trailing tokens, invalid bytes and destination size.
use contract_syntax::Step;
#[path = "case-abi/script.rs"]
mod k;
include!("answer.rs");
fn main() {
    let mut seed = 0x251101u32;
    let mut dst = [0u8; 8192];
    let mut refusals = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut src = format!("test \"lock-{seed}λ\"\n");
        if i % 4096 == 0 {
            src.push_str(&"  expect wakelock held\n".repeat(255));
        }
        for j in 0..(seed >> 30) {
            let word = if (seed >> j) & 1 == 1 {
                "held"
            } else {
                "released"
            };
            src.push_str(&format!("  expect wakelock {word}\n"));
        }
        let words = [
            "held",
            "released",
            "held by \"a\"",
            "on",
            "Held",
            "screen",
            "",
            "\"held\"",
            "released extra",
            "held   ",
            "  released",
        ];
        let word = words[(seed >> 8) as usize % words.len()];
        src.push_str(&format!("  expect wakelock {word}\n"));
        let expected = script_answer(&src);
        refusals += expected.starts_with("syntax-") as usize;
        let n = k::cli_case_script(src.as_bytes(), &mut dst).unwrap();
        assert_eq!(n as usize, expected.len(), "{src:?}, expected {expected:?}");
        assert_eq!(&dst[..n as usize], expected.as_bytes(), "{src:?}");
        if i % 16 == 0 {
            assert_eq!(
                k::cli_case_script(src.as_bytes(), &mut dst[..n as usize - 1]).unwrap(),
                u32::MAX,
                "{src:?}"
            );
            let mut raw = src.into_bytes();
            raw[6] = 0x80 + ((i / 16) % 128) as u8;
            assert!(std::str::from_utf8(&raw).is_err());
            assert_eq!(
                k::cli_case_script(&raw, &mut dst).unwrap(),
                u32::MAX,
                "{raw:?}"
            );
        }
    }
    println!(
        "seed {} inputs 1000000 refusals {refusals} invalid 62500 short 62500",
        0x251101
    );
}
