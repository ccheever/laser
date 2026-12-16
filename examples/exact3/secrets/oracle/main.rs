#[cfg(test)]
mod contract;
mod android;
mod desktop;
mod errors;
mod memory;
mod inspection;
mod trail;
mod lease_state;
mod publication;
mod slot;
use exact_secrets::*;
use std::collections::BTreeSet;
use std::fmt::Write;
use std::path::Path;

fn bytes(s: impl AsRef<[u8]>) -> String {
    let mut r = String::from("b\"");
    for b in s.as_ref() {
        match b {
            b' '..=b'!' | b'#'..=b'[' | b']'..=b'~' => r.push(*b as char),
            _ => write!(r, "\\x{b:02x}").unwrap(),
        }
    }
    r.push('"');
    r
}

fn names(root: &Path) -> Vec<String> {
    let mut keys = BTreeSet::new();
    for path in [
        "tests/seeded.rs",
        "src/memory_tests.rs",
        "src/file/tests.rs",
        "src/file/oauth/tests.rs",
        "src/file/directory/platform/tests.rs",
        "src/desktop_tests.rs",
    ] {
        let src = std::fs::read_to_string(root.join(path)).unwrap();
        for line in src.lines() {
            for method in [
                "read_typed",
                "write_typed",
                "read_credential",
                "write_credential",
                "write_credential_if",
                "try_flight",
                "canonical_target_name",
            ] {
                if let Some((_, rest)) = line.split_once(&format!("{method}(\"")) {
                    keys.insert(rest.split('"').next().unwrap().to_string());
                }
            }
        }
    }
    for key in ["", ".", "..", ".a", "_-", "é", "A", "a\0b", "0", "a..."] {
        keys.insert(key.to_string());
    }
    for n in [63, 64, 65] {
        keys.insert("a".repeat(n));
    }
    let mut seed = 0x534543u32;
    for n in 1..=32 {
        let mut key = String::new();
        for _ in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            key.push(b"abcq._-0Z/"[(seed >> 8) as usize % 10] as char);
        }
        keys.insert(key);
    }
    keys.into_iter().collect()
}

fn code(r: Result<(), SecretError>) -> u32 {
    match r {
        Ok(()) => 0,
        Err(SecretError::InvalidName(s)) if s.starts_with("choose") => 2,
        Err(SecretError::InvalidName(_)) => 1,
        _ => panic!(),
    }
}

fn main() {
    if std::env::args().nth(2).as_deref() == Some("trail") {return trail::emit();}
    if std::env::args().nth(2).as_deref() == Some("lease_state") {return lease_state::emit();}
    if std::env::args().nth(2).as_deref() == Some("inspection") {return inspection::emit();}
    if std::env::args().nth(2).as_deref() == Some("errors") {
        return errors::emit();
    }
    if std::env::args().nth(2).as_deref() == Some("slot") {
        return slot::emit();
    }
    if std::env::args().nth(2).as_deref() == Some("desktop") {
        publication::publication();
        return desktop::emit();
    }
    if std::env::args().nth(2).as_deref() == Some("memory") {
        return memory::emit();
    }
    let root = std::env::args().nth(1).unwrap();
    let root = Path::new(&root);
    if std::env::args().nth(2).as_deref() == Some("android") {
        return android::emit(root);
    }
    for (i, name) in names(root).iter().enumerate() {
        let s = bytes(name);
        let a = code(check_name(name));
        let b = code(check_app_name(name));
        println!("pub fn test_sec_name_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn sec_name(name: {s},app: false)=={a} and sec_name(name: {s},app: true)=={b}");
    }
}
