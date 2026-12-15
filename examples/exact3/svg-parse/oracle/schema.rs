use exact_svg_parse::*;
mod k {
    include!(concat!(env!("D"), "/abi/schema.rs"));
}

fn main() {
    let source = std::fs::read(concat!(env!("R"), "/kernel/tables/schema.json")).unwrap();
    let mut dst = vec![0; source.len()];
    assert_eq!(k::svg_generate(&source[..123], &mut dst).unwrap(), u32::MAX);
    assert_eq!(k::svg_generate(&source, &mut dst[..20]).unwrap(), u32::MAX);
    let n = k::svg_generate(&source, &mut dst).unwrap() as usize;
    let generated = include_str!("../generated.lsrk");
    assert_eq!(&dst[..n], generated.as_bytes());
    let rust = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut rows = 0;
    for (name, prefix) in [
        ("NodeType", "NODE"),
        ("PropId", "PROP"),
        ("StyleId", "STYLE"),
    ] {
        let body = rust
            .split_once(&format!("pub enum {name} {{"))
            .unwrap()
            .1
            .split_once('}')
            .unwrap()
            .0;
        for row in body.lines().filter(|x| x.contains(" = ")) {
            let (variant, value) = row.trim().trim_end_matches(',').split_once(" = ").unwrap();
            assert!(
                generated
                    .lines()
                    .any(|line| line == format!("const SVG_{prefix}_{variant}: u32={value}"))
            );
            rows += 1;
        }
    }
    assert_eq!(generated.lines().count(), rows + 4);
    assert!(generated.contains(&format!("b\"{}|\"", COLOR_ROLES.join("|"))));
    println!(
        "{rows} variants and {} roles match Rust generation on native64",
        COLOR_ROLES.len()
    );
}
