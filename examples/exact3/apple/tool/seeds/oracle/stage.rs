use exact_apple_tool::build::seed_patches::*;
use std::{fs, os::unix::ffi::OsStringExt, path::PathBuf};

fn main() {
    let head = fs::read(exact_apple_tool::root().join("apple/swift/Head.swift")).unwrap();
    let root = PathBuf::from("stage-fixtures");
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    fs::create_dir(&root).unwrap();
    std::env::set_current_dir(root).unwrap();
    for i in 0..17 {
        let dir = PathBuf::from(i.to_string());
        let swift = dir.join("apple/swift");
        fs::create_dir_all(&swift).unwrap();
        let src = swift.join("Head.swift");
        let mut output = dir.join("out/nested");
        if i != 3 {
            fs::write(&src, &head).unwrap();
        }
        let mut paths = vec![
            dir.join("Head.swift"),
            swift.join("other.swift"),
            src.clone(),
        ];
        let mut pick = SeedSelection::All;
        match i {
            1 => pick = SeedSelection::Only("head-drops-title"),
            2 => pick = SeedSelection::Only("unknown"),
            4 => {
                fs::write(&src, b"").unwrap();
            }
            5 => {
                fs::write(&src, b"\xff").unwrap();
            }
            6 => {
                fs::write(dir.join("out"), b"block").unwrap();
            }
            7 => {
                fs::create_dir_all(output.join("Head.swift")).unwrap();
            }
            8 => {
                paths.push(swift.join("Style.swift"));
            }
            9 => {
                paths[2] = dir.join("apple//./swift/./Head.swift/");
            }
            10 => {
                paths[2] = swift.join(std::ffi::OsString::from_vec(vec![255]));
            }
            11 => {
                pick = SeedSelection::Only("accepts-removed-control");
            }
            12 => {
                paths = vec![src.clone(), src.clone()];
                output = dir.join("existing/");
                fs::create_dir_all(&output).unwrap();
            }
            13 => {
                paths = vec![
                    dir.join("wrong/swift/Head.swift"),
                    dir.join("apple/more/Head.swift"),
                    swift.join(".."),
                ];
            }
            _ => {}
        }
        let result = match i {
            0 | 8 => stage_development_sources(true, &mut paths, &output),
            14 => stage_development_sources(false, &mut paths, &output),
            15 => stage_file(&src, &output, pick).map(|p| paths[2] = p),
            16 => stage_file(
                &dir.join("other.swift"),
                &output,
                SeedSelection::Only("invalid"),
            )
            .map(|p| paths[0] = p),
            _ => stage_sources(&mut paths, &output, pick),
        };
        let staged = if i == 0 || i == 8 {
            output.join("seeded_swift/Head.swift")
        } else {
            output.join("Head.swift")
        };
        println!("{i} {result:?} {paths:?} {:?}", fs::read(staged).ok());
        assert_eq!(
            fs::read(&src).ok(),
            if i == 3 {
                None
            } else if i == 4 {
                Some(vec![])
            } else if i == 5 {
                Some(vec![255])
            } else {
                Some(head.clone())
            }
        );
    }
}
