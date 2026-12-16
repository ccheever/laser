// Optional 64-bit integration checks. Keep one large fixture alive at a time.
use exact_apple_tool::build::seed_patches as original;
use std::{fs, path::Path};
mod seed_patches;
type Result<T> = std::result::Result<T, String>;

fn main() {
    let n = 1usize.checked_shl(32).unwrap();
    let mut reg = original::SeedRegistry {
        schema_version: 1,
        retired_seeds: vec![],
        patches: vec![original::SeedPatch {
            file: "x".into(),
            seeds: vec![],
            infrastructure: false,
            find: "needle".into(),
            replace: "end".into(),
        }],
    };
    let mut port = seed_patches::SeedRegistry {
        schema_version: 1,
        retired_seeds: vec![],
        patches: vec![seed_patches::SeedPatch {
            file: "x".into(),
            seeds: vec![],
            infrastructure: false,
            find: "needle".into(),
            replace: "end".into(),
        }],
    };
    {
        // Move the field between registries to avoid cloning it.
        reg.retired_seeds.push("q".repeat(n));
        let known = reg.contains_seed(&reg.retired_seeds[0]);
        let files = reg.files();
        let expected = reg
            .apply_to_source("x", "needle", original::SeedSelection::All)
            .unwrap();
        let names: Vec<_> = files.into_iter().map(str::to_owned).collect();
        std::mem::swap(&mut reg.retired_seeds, &mut port.retired_seeds);
        assert!(known && port.contains_seed(&port.retired_seeds[0]));
        assert!(port
            .files()
            .into_iter()
            .eq(names.iter().map(String::as_str)));
        assert_eq!(
            port.apply_to_source("x", "needle", seed_patches::SeedSelection::All)
                .unwrap(),
            expected
        );
        println!("registry_field_bytes {}", port.retired_seeds[0].len());
        port.retired_seeds.clear();
    }
    {
        let mut text = String::with_capacity(n + 6);
        text.extend(std::iter::repeat_n('a', n));
        text.push_str("needle");
        let reference = reg
            .apply_to_source("x", &text, original::SeedSelection::All)
            .unwrap();
        let result = port
            .apply_to_source("x", &text, seed_patches::SeedSelection::All)
            .unwrap();
        assert!(result == reference && &result[n..] == "end");
        println!("source_bytes {}", text.len());
        println!("output_bytes {}", result.len());
    }
    // A sparse file still has to be read to EOF, validated and searched.
    let src = Path::new("Head.swift");
    let file = fs::File::create_new(src).unwrap();
    file.set_len((n + 1) as u64).unwrap();
    drop(file);
    let dir = Path::new("stage");
    let expected = original::stage_file(src, dir, original::SeedSelection::All).unwrap_err();
    let got = seed_patches::stage_file(src, dir, seed_patches::SeedSelection::All).unwrap_err();
    assert_eq!(got, expected);
    assert!(got.ends_with("found 0") && !dir.exists());
    println!("staged_input_bytes {}", fs::metadata(src).unwrap().len());
    println!("refusal_bytes {}", got.len());
    fs::remove_file(src).unwrap();
}
