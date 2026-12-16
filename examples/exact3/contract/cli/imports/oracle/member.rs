include!("predicate.rs");

fn main() {
    let cases = include_str!("members.rs");
    let mut paths = std::collections::BTreeSet::new();
    for part in cases.split(r#"members \""#).skip(1) {
        let (path, _) = part.split_once(r#"\""#).unwrap();
        paths.insert(path.to_owned());
    }
    assert!(!paths.is_empty());
    for prefix in ["", ".", "..", "./", "../", "/", ".../", "./.", "../a/"] {
        for end in ["", ".contract", "x.contract", "a.contract/", "x.contrac", "x.Contract"] {
            paths.insert(format!("{prefix}{end}"));
        }
    }
    let mut seed = 742u32;
    for _ in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        paths.insert(format!("{}{seed}.contract", if seed & 1 != 0 {"./"} else {"x/"}));
    }
    for path in paths {
        println!("{}\t{}", allowed(&path), path);
    }
}
