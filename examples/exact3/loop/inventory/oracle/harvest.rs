#[test]
fn inventory_vectors() {
    use serde_json::json;
    let mut cases = vec![];
    let mut path = |p: &str, d: &str| {
        cases.push(json!(["path",p,d,crate::under(p,d),crate::validate_path(p).is_ok(),crate::lockfiles::input(p)]));
    };
    for p in ["", "/", ".", "./x", "..", "p/../x", "p/..", "p/./", ".x", "p/.../x", "p//x", "p", "pp", "p/z", "Cargo.toml", "Cargo.lock", "cargo.lock", "Cargo.lock/", "Cargo.lockx", "xCargo.lock", "xCargo.toml", "/Cargo.lock", "a/Cargo.toml", "a/Cargo.lock", "a/Cargo.lock\0", "é/\n"] {
        path(p,"p");
    }
    path("", "");
    path("xyz", "");
    path("ab", "abc");
    for line in include_str!("tests/lock.rs").lines().chain(include_str!("../tests/lockfiles.rs").lines()) {
        for p in line.split('"').filter(|s| s.ends_with("Cargo.toml") || s.ends_with("Cargo.lock")) {
            path(p, "leaf");
        }
    }
    let mut seed = 7521u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let s:String=(0..12).map(|i| b"/.ab"[((seed>>(2*i)) & 3) as usize] as char).collect();
        path(&s, &s[..3]);
    }
    std::fs::write(std::env::var("LO_VECTORS").unwrap(),serde_json::to_string_pretty(&cases).unwrap()).unwrap();
}
