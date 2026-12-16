// Run via the public crate against both stock and adapted implementations.
use contract_lower::{Profile, icons, image_svg_paths, lower_all, tags};
use std::{fs, path::Path};

fn main() {
    let root = Path::new("runtime").canonicalize().unwrap();
    let assets = root.join("assets");
    fs::create_dir_all(&assets).unwrap();
    fs::create_dir_all(root.join("web")).unwrap();
    fs::write(root.join("web/Cargo.toml"), "").unwrap();
    fs::write(root.join("app.json"), r#"{"host":{"linux":{},"ios":{}}}"#).unwrap();
    fs::write(
        assets.join("a.svg"),
        "<svg viewBox=\"0 0 8 8\"><path d=\"M1 1L3 3Z\"/></svg>",
    )
    .unwrap();
    fs::write(assets.join("broken.svg"), "<svg").unwrap();
    fs::write(assets.join("invalid.svg"), [b'a', 0xff]).unwrap();
    fs::write(assets.join("short.svg"), [b'a', 0xe0, 0xb5]).unwrap();
    fs::write(assets.join("mock.ttf"), "no axes").unwrap();
    // Place fvar beyond the largest possible directory loan.
    let mut font = vec![0u8; 1_048_576];
    font[5] = 1;
    font[12..16].copy_from_slice(b"fvar");
    font[20..24].copy_from_slice(&1_048_576u32.to_be_bytes());
    font[24..28].copy_from_slice(&32u32.to_be_bytes());
    font.extend_from_slice(
        b"\0\x01\0\0\0\x10\0\0\0\x01\0\x10\0\0\0\0wght\0\x64\0\0\0\0\0\0\x03\x84\0\0",
    );
    fs::write(assets.join("variable.ttf"), font).unwrap();
    fs::write(assets.join("bad.wav"), "not a wave").unwrap();
    for (name, frames) in [("limit", 80_000u32), ("past", 80_001), ("eleven", 88_000)] {
        let mut bytes = fs::read(assets.join("good.wav")).unwrap();
        bytes.resize(44 + usize::try_from(frames).unwrap() * 2, 0);
        for (offset, word) in [
            (4, 36 + 2 * frames),
            (24, 8000),
            (28, 16000),
            (40, 2 * frames),
        ] {
            bytes[offset..offset + 4].copy_from_slice(&word.to_le_bytes());
        }
        fs::write(assets.join(format!("{name}.wav")), bytes).unwrap();
    }
    let mut padded = fs::read(assets.join("a.svg")).unwrap();
    padded.resize(65536, b' ');
    fs::write(assets.join("limit.svg"), &padded).unwrap();
    padded.push(b' ');
    fs::write(assets.join("past.svg"), &padded).unwrap();
    let package = icons::Home {
        root: Some(&root),
        package: Some("test"),
    };
    for path in ["assets/a.svg", "assets/gone.svg", "app.json"] {
        println!("confined {path} {}", package.leaves(&root.join(path)));
    }
    for file in [
        "a.svg",
        "broken.svg",
        "invalid.svg",
        "short.svg",
        "gone.svg",
        "a|b.svg",
        "limit.svg",
        "past.svg",
    ] {
        let icon = exact_forma::Icon {
            name: "icon.test".into(),
            sf: Some("star".into()),
            material: None,
            svg: Some(file.into()),
            line: 1,
            written: 1,
            col: 1,
        };
        let home = icons::Home::of(&icon, Some(&root), &[], &[]);
        println!(
            "icon {file} {:?} {:?} {:?}",
            icons::written_in(&icon, &[], &[]),
            home.svg(file).unwrap().strip_prefix(&root).unwrap(),
            icons::draws(&icon, &root, home)
        );
    }
    println!("targets {:?}", icons::shipped_targets(&root));
    for (declarations, view) in [
        (
            "",
            "column\n      image \"assets/a.svg\"\n      image \"./assets/a.svg\"",
        ),
        ("", "image \"assets/broken.svg\""),
        ("", "image \"assets/invalid.svg\""),
        ("", "image \"assets/short.svg\""),
        ("", "image \"ASSETS/file.png\""),
        (
            "color-profile --brand src=\"assets/brand.icc\"",
            "text \"ok\"",
        ),
        (
            "color-profile --brand rendering-intent=\"invalid\"",
            "text \"bad\"",
        ),
        (
            "font \"Body\" = \"assets/mock.ttf\"",
            "text \"ok\" font-family=\"Body, serif\"",
        ),
        (
            "font \"Variable\" = \"assets/variable.ttf\"",
            "text \"ok\" font-family=\"Variable\"",
        ),
        ("font \"Body\" = \"assets/absent.ttf\"", "text \"bad\""),
        ("sound \"assets/good.wav\"", "text \"ok\""),
        (
            "sound \"assets/good.wav\"\nsound \"assets/limit.wav\"\nsound \"assets/good.wav\"",
            "text \"ok\"",
        ),
        ("sound \"assets/limit.wav\"", "text \"ok\""),
        ("sound \"assets/past.wav\"", "text \"ok\""),
        ("sound \"assets/eleven.wav\"", "text \"ok\""),
        ("sound \"assets/bad.wav\"", "text \"bad\""),
        ("sound \"assets/missing.wav\"", "text \"bad\""),
    ] {
        let source = format!("{declarations}\ncomponent App\n  view\n    {view}\n");
        let file = contract_syntax::parse(&source).unwrap();
        let checked = contract_types::check(&file, tags::style).unwrap();
        let analysis = contract_analyze::check(&checked).unwrap();
        let mut warnings = Vec::new();
        let plan = lower_all(
            &checked,
            &analysis,
            Some(&root),
            false,
            Profile::Web,
            Some(&mut warnings),
        )
        .map(|(plan, _)| plan.encode());
        println!("lower {:?} {plan:?} {warnings:?}", image_svg_paths(&file));
    }
}
