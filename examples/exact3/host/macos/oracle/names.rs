use std::collections::BTreeSet;
use std::path::Path;

fn harvest(dir: &Path, names: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            harvest(&path, names);
        } else if path.extension().is_some_and(|s| s == "rs") {
            let text = std::fs::read_to_string(path).unwrap();
            for call in text.split("::defaults_for(\"").skip(1) {
                if let Some((name, _)) = call.split_once("\")") {
                    if !name.contains(['"', '\\']) {
                        names.insert(name.into());
                    }
                }
            }
        }
    }
}

fn names(root: &Path) -> Vec<String> {
    let mut names = BTreeSet::new();
    harvest(&root.join("tests"), &mut names);
    harvest(&root.join("src"), &mut names);
    assert!(names.contains("hello") && names.contains("frame-test"));
    for s in ["", "🎁", "A-Z_a.09", "é.é", "\0", " / ", "abcdefgh", "漢字+._"] {
        names.insert(s.into());
    }
    names.insert((0..=127).map(char::from).collect());
    let mut seed = 1252u32;
    for length in 1..=32 {
        names.insert((0..length).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            char::from((seed >> 25) as u8)
        }).collect());
    }
    names.into_iter().collect()
}
