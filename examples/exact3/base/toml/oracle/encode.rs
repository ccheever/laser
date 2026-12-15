#![allow(dead_code)]
use serde::{Deserialize, Serialize};
include!(concat!(env!("LIBDIR"), "/consumer.rs"));
mod k {
    include!(env!("BINDINGS"));
}

// Field tags and names are part of the K consumer's call contract. Rust
// does no TOML formatting on the input side.
const FIELDS:&[u8]=b"\x0ename\0\x0estatus\0\x0estop\0\x0fpumps\0\x0ffuel\0\x0fentropy_draws\0\x09template_eligible\0\x0fburst_calls\0\x08compile_ms\0\x08cold_ms\0\x08burst_median_ms\0\x08burst_max_ms\0\x08fresh_median_ms\0";
fn pack(ledger: &Ledger) -> (Vec<u8>, Vec<u32>) {
    let mut text = vec![];
    let mut data = vec![];
    for row in &ledger.fixture {
        for x in [&row.name, &row.status, &row.stop] {
            data.extend([text.len() as u32, x.len() as u32]);
            text.extend(x.as_bytes());
        }
        for bits in [
            row.pumps,
            row.fuel,
            row.entropy_draws,
            row.template_eligible as u64,
            row.burst_calls as u64,
            row.compile_ms.to_bits(),
            row.cold_ms.to_bits(),
            row.burst_median_ms.to_bits(),
            row.burst_max_ms.to_bits(),
            row.fresh_median_ms.to_bits(),
        ] {
            data.extend([bits as u32, (bits >> 32) as u32]);
        }
    }
    (text, data)
}
fn bytes(b: &[u8]) -> String {
    b.iter().map(|v| format!("\\x{v:02x}")).collect()
}
fn check(ledger: Ledger, name: &str, vector: Option<usize>) {
    let (text, data) = pack(&ledger);
    let want = toml::to_string(&ledger).unwrap();
    let manifest = toml::to_string(&apple(name)).unwrap();
    let start = TEMPLATE.find("TABLE_PACKAGE").unwrap() as u32;
    let end = start + "TABLE_PACKAGE".len() as u32;
    if let Some(i) = vector {
        let data: Vec<_> = data.iter().flat_map(|x| x.to_le_bytes()).collect();
        println!("pub fn test_encoder_{i}() -> bool:\n\treturn be_verify(fields: b\"{}\", text: b\"{}\", data: b\"{}\", want: b\"{}\", source: b\"{}\", start: {start}, end: {end}, name: b\"{}\", manifest: b\"{}\")",bytes(FIELDS),bytes(&text),bytes(&data),bytes(want.as_bytes()),bytes(TEMPLATE.as_bytes()),bytes(name.as_bytes()),bytes(manifest.as_bytes()));
        return;
    }
    let mut dst = vec![
        0;
        want.len()
            .max(manifest.len())
            .max(TEMPLATE.len() + name.len() * 6 + 16)
    ];
    let got =
        k::base_toml_records(b"fixture", FIELDS, &text, &data, &mut dst[..want.len()]).unwrap();
    assert_eq!(got, want.len() as i64, "{ledger:?}");
    assert_eq!(
        std::str::from_utf8(&dst[..want.len()]).unwrap(),
        want,
        "{ledger:?}"
    );
    let mut doc = vec![0; dst.len()];
    let size =
        k::base_toml_expand(TEMPLATE.as_bytes(), start, end, name.as_bytes(), &mut doc).unwrap();
    assert!(size > 0);
    let mut e = [0; 512];
    let mut t = vec![0; size as usize];
    assert!(
        k::base_toml_sorted(&doc[..size as usize], &mut e, &mut t).unwrap() > 0,
        "{name:?}"
    );
    let n = k::base_toml_render(&e, &t, 0, true, &mut dst).unwrap();
    assert_eq!(&dst[..n as usize], manifest.as_bytes(), "{name:?}");
}
fn generated(seed: u64) -> Ledger {
    let row = Row {
        name: format!("library{seed}"),
        status: "stop".into(),
        stop: "é\n\t\\\"".into(),
        pumps: seed,
        fuel: seed / 2,
        entropy_draws: seed / 3,
        template_eligible: seed & 1 == 0,
        burst_calls: 20,
        compile_ms: 0.5,
        cold_ms: -0.0,
        burst_median_ms: 0.0,
        burst_max_ms: f64::from_bits(seed),
        fresh_median_ms: 0.00001,
    };
    Ledger {
        fixture: vec![
            row;
            match seed % 13 {
                0 => 0,
                1 => 2,
                _ => 1,
            }
        ],
    }
}
fn main() {
    let arg = std::env::args().nth(1).unwrap();
    if arg == "vectors" {
        for (i, seed) in [0, 1, 2, u64::MAX, 0x7ff0000000000000, 0x8000000000000000]
            .into_iter()
            .enumerate()
        {
            check(
                generated(seed),
                ["pkg", "", "a\\b", "\"a\nb", "'\u{0}", "é"][i],
                Some(i),
            );
        }
        return;
    }
    let root = std::path::PathBuf::from(std::env::var("RUST_TREE").unwrap());
    let real = std::fs::read_to_string(root.join("js/ibex/sdk-matrix-ledger.toml")).unwrap();
    check(toml::from_str(&real).unwrap(), PACKAGE, None);
    let mut seed = 1167809u64;
    let n = arg.parse::<usize>().unwrap();
    for _ in 0..n {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        check(
            generated(seed),
            &format!(
                "x{seed}{}",
                ["\"", r"\", "'", "\n'\"\r", "é", "\0"][seed as usize % 6]
            ),
            None,
        )
    }
    println!("ordered ledgers and interpolated Apple manifests {n} mismatch 0")
}
