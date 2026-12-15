include!(env!("PRIVATE_TAG"));

fn main() {
    let mut tags: Vec<String> = [
        "x-notes-embed",
        "notvalid",
        "",
        "a",
        "a-",
        "a-b",
        "z-9",
        "a--",
        "a-0",
        "a-.",
        "a-_",
        "a-/",
        "a-:",
        "a-\u{60}",
        "a-{",
        "\u{60}-x",
        "{-x",
        "A-b",
        "_-b",
        "é-é",
        "annotation-xml",
        "color-profile",
        "font-face",
        "font-face-src",
        "font-face-uri",
        "font-face-format",
        "font-face-name",
        "missing-glyph",
        "missing-glyphs",
        "font-face-",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    let mut seed = 1212002u32;
    for n in 0..64 {
        let mut tag = String::from("x-");
        for _ in 0..n % 13 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            tag.push((32 + (seed >> 24) % 95) as u8 as char);
        }
        tags.push(tag);
    }
    for tag in tags {
        let valid = valid_custom_element_tag(&tag);
        #[cfg(link_web)]
        {
            use exact_static_web::{build_embed, Build, EmbedBuild};
            let missing = std::env::temp_dir().join("absent-app");
            assert!(!missing.exists());
            let options = Build {
                app: missing.clone(),
                out: missing.join("out"),
                development: false,
                fragment: None,
            };
            let embed = EmbedBuild {
                custom_element: Some(tag.clone()),
                ..Default::default()
            };
            let result = build_embed(&options, &embed);
            assert_eq!(
                result
                    .findings
                    .iter()
                    .any(|d| d.message.contains("--element ")),
                !valid,
                "{tag:?} {result:?}"
            );
        }
        println!("{}\t{}", tag, valid);
    }
}
