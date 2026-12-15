use exact_game_core::{assemble_autosave, AutosaveError};
use exact_game_durable::FaultStore;
fn main() {
    let source = include_str!(concat!(
        env!("RUST_TREE"),
        "/game/core/tests/autosave_019.rs"
    ));
    let mut cases: Vec<String> = source
        .split("AutosaveTracker::new(\"")
        .skip(1)
        .map(|s| s.split('"').next().unwrap().to_string())
        .collect();
    for n in [0, 1, 31, 32, 33, 64] {
        cases.push("x".repeat(n));
    }
    for b in 0..=127u8 {
        cases.push(format!("a{}-", b as char));
    }
    cases.push("ä".into());
    let mut seed = 19u32;
    for n in 0..36 {
        cases.push(
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (32 + seed % 95) as u8 as char
                })
                .collect(),
        );
    }
    let store = FaultStore::default();
    let reference = |s: &str| match assemble_autosave(&store, s).unwrap_err() {
        AutosaveError::InvalidPrefix => 5u32,
        AutosaveError::NoCommittedRoot => 4,
        e => panic!("{e:?}"),
    };
    {
        println!("pub fn test_gc_archives_prefixes() -> bool:");
        println!("\tlet empty=gc_archives_select(valid: 0, a: 0, b: 0)");
        for s in &cases {
            let bytes = s.bytes().map(|b| format!("\\x{b:02x}")).collect::<String>();
            let expected = reference(s);
            if expected == 4 {
                println!("\tif gc_archives_prefix(b\"{bytes}\")!=0 or empty!=4: return false");
            } else {
                println!("\tif gc_archives_prefix(b\"{bytes}\")!={expected}: return false");
            }
        }
        println!("\treturn true");
    }
}
