use exact_game_store::{Entity, Work};
use std::{io::Write, panic::Location};

fn entry(out: &mut impl Write, tag: &str, at: u32, a: Entity, b: Entity, key: &str) {
    write!(out, "{tag},{at},{},{},{},{},", a.index, a.generation, b.index, b.generation).unwrap();
    for byte in key.as_bytes() {
        write!(out, "{byte:02x}").unwrap();
    }
    writeln!(out).unwrap();
}

pub fn trace() {
    let mut out = std::fs::File::create(std::env::var("TIE_VECTORS").unwrap()).unwrap();
    let mut seed = 1183077;
    let w = Work::default();
    let alias = w.clone();
    let sites = [
        Location::caller(),
        Location::caller(),
        Location::caller(),
    ];
    for count in [0, 5, 1, 32, 0, 2] {
        for i in 0..count {
            let mut draw = || crate::next(&mut seed);
            let at = draw() % sites.len() as u32;
            let a = Entity { index: draw(), generation: draw() };
            let b = Entity { index: draw(), generation: draw() };
            let key = match i % 6 {
                0 => "0".to_string(),
                1 => String::new(),
                2 => "ø\0𝄞".to_string(),
                3 => "X".repeat(127),
                _ => format!("{:?}", (a.index, b.generation)),
            };
            entry(&mut out, "add", at, a, b, &key);
            w.note_tie((sites[at as usize], a, b, key));
        }
        alias.reset();
        let other = Work::default();
        w.copy_mode(&other);
        assert!(other.ties().is_empty());
        for (location, a, b, key) in alias.ties() {
            let at = sites.iter().position(|&site| site == location).unwrap();
            entry(&mut out, "read", at as u32, a, b, &key);
        }
        assert!(w.ties().is_empty());
        writeln!(out, "clear").unwrap();
    }
}
