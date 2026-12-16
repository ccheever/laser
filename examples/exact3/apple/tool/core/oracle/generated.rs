// The reader bodies themselves are copied from core_product.rs at the pin.
// These are the two external constructors needed to expose the observable
// finding text and the inputs to Selected::named.
type Result<T> = std::result::Result<T, String>;
struct Failure;
impl Failure {
    fn finding(s: String, _: &[&str]) -> String {
        s
    }
}
struct Selected {
    own: Option<Own>,
    observed: bool,
}

fn bytes(mut f: impl FnMut(&mut [u8]) -> std::result::Result<i64, k::LaserError>) -> Vec<u8> {
    let mut dst = vec![0; 48];
    let mut n = f(&mut dst).unwrap();
    if n < 0 {
        dst.resize((-n) as usize, 0);
        n = f(&mut dst).unwrap();
        assert_eq!(n as usize, dst.len());
    }
    dst.truncate(n as usize);
    dst
}

fn readers(i: usize, r: u32) -> (bool, bool) {
    let catalogue = [
        "rust",
        "rust-native",
        "rust-vectors",
        "rust-admission",
        "rust-typography",
        "rust-vectors-native",
        "rust-vectors-typography",
        "rust-vectors-admission",
        "Rust",
        "rust-images",
        "",
        "\0",
        "rust-",
        "rust\n",
        "β",
        "rust",
    ][r as usize & 15];
    let piece = [
        "session",
        "shown",
        "inputs",
        "transport",
        "session\0",
        "SHOWN",
        "",
        "inputs\n",
    ][(r >> 4) as usize & 7];
    let suffix = ["", "-images", "", "-images-images"][(r >> 7) as usize & 3];
    let mut catalogue = format!("{catalogue}{suffix}");
    if i % 37 == 0 {
        catalogue.push(char::from((i / 37) as u8));
    }
    let c = catalogue.as_bytes();
    let p = piece.as_bytes();
    let a = admit(r & 512 != 0, &catalogue, piece);
    let package = bytes(|d| k::at_core_package(c, p, d));
    match &a {
        Ok((name, lib)) => {
            let mut want = Vec::new();
            for s in [name, lib] {
                want.extend((s.len() as u32).to_le_bytes());
                want.extend(s.as_bytes());
            }
            assert_eq!(package, want, "{i} {catalogue:?} {piece:?}");
        }
        Err(msg) => {
            assert!(package.is_empty(), "{i} {catalogue:?} {piece:?}");
            assert_eq!(
                bytes(|d| k::at_core_finding(c, p, d)),
                msg.as_bytes(),
                "{i} {catalogue:?} {piece:?}"
            );
        }
    }
    let flags = match (r >> 26) % 4 {
        0 => 0,
        1 => 1 << (i / 4 % 20),
        _ => r >> 12,
    };
    let plan = fixture(&catalogue, piece, flags);
    let minimal = plan.uses_no_std();
    assert_eq!(
        k::at_core_no_std(flags, c, p).unwrap(),
        minimal,
        "{i} {flags} {catalogue:?} {piece:?}"
    );

    let tag = (r >> 10) % 5;
    let observed = r & (1 << 14) != 0;
    let own = [
        Some(Own::Core),
        Some(Own::Seed),
        Some(Own::Tier2),
        Some(Own::DynamicCore),
        None,
    ][tag as usize];
    let mask = tag | ((observed as u32) << 3);
    let part = [
        "</dict></plist>",
        "</dict>",
        "</plist>",
        "",
        "𐀀",
        "</dict></plist></dict></plist>",
        "\r\n",
        "<key>",
    ][(r >> 16) as usize & 7];
    let mut plist = format!("{}{}{:x}{}", char::from(i as u8), part, r, part);
    if i % 2 == 0 {
        plist.push_str("</dict></plist>");
    }
    let want = Selected { own, observed }.named(plist.clone());
    assert_eq!(
        bytes(|d| k::at_core_named(mask, plist.as_bytes(), d)),
        want.as_bytes(),
        "{i} {mask} {plist:?}"
    );
    (a.is_ok(), minimal)
}

fn boundaries() -> (usize, usize) {
    assert_eq!(
        k::at_core_step(&mut [], 0, 0, false, false, false, false).unwrap(),
        u32::MAX
    );
    let mut invalid = 0;
    for byte in 0..=255u8 {
        let data = [byte];
        let mut buf = [0; 4];
        let text = std::str::from_utf8(&data);
        let n = k::at_core_named(8, &data, &mut buf).unwrap();
        assert_eq!(n, if text.is_err() { 0 } else { 1 }, "byte={byte}");
        if text.is_err() {
            invalid += 1;
        }
        assert_eq!(k::at_core_artifact(&data, b"lib", &mut buf).unwrap(), 0);
    }
    let mut deep = 0;
    for depth in [0, 1, 124, 125, 126, 127, 128, 129, 256, 4096] {
        let line = format!(
            r#"{{"reason":"compiler-artifact","target":{{"name":"lib"}},"filenames":["a.a"],"extra":{}0{}}}"#,
            "[".repeat(depth),
            "]".repeat(depth)
        );
        let expected = artifact_archive(&line, "lib").unwrap_or_default();
        assert_eq!(
            bytes(|d| k::at_core_artifact(line.as_bytes(), b"lib", d)),
            expected.as_os_str().as_encoded_bytes(),
            "depth={depth}"
        );
        deep += 1;
    }
    (invalid, deep)
}
