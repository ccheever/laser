use exact_android_tool::Product;
use sha2::{Digest, Sha256};

fn bytes_case(tag: &str, data: &[u8], expected: &[u8], expression: &str, is_bool: bool) {
    let n = expected.len();
    let verdict = if is_bool {
        String::new()
    } else {
        format!("=={n}")
    };
    let answer = expected
        .iter()
        .map(|b| format!("\\x{b:02x}"))
        .collect::<String>();
    emit(tag,data,format!("var dst: FixedArray[u8,{}]=fixed_new()|return {expression}{verdict} and dst.as_slice().eq_at(0,b\"{answer}\")",n.max(1)));
}

fn host_cases() {
    let mut seed = 0x5fd1_u64;
    let mut count = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let n = (seed >> 32) as usize;
        let dir = [
            "res",
            "res/",
            "RES",
            "assets",
            "res/drawable",
            "res/xml",
            "res/values",
            "res/raw",
            "res/../raw",
        ][n % 9];
        let ext = [
            "xml", "png", "jpg", "9.png", "bin", "", "apk", "XML", "xml/", "webp",
        ][(n / 16) % 10];
        let sep = [
            ".", "/.", "$", "💡", "\n", "\0", "\r\n", "\\", "\"", "\u{0001}", "..", "",
        ][(n / 256) % 12];
        let c = char::from(i as u8);
        let path = format!("{dir}/{c}{sep}{n}.{ext}");
        assert_eq!(
            resource_permitted(&path),
            crate::ffi::at_resource(path.as_bytes()).unwrap(),
            "{path:?}"
        );
        let mut dst = [0; 256];
        let len = crate::ffi::at_literal(path.as_bytes(), &mut dst).unwrap();
        assert_eq!(
            literal(&path).unwrap().as_bytes(),
            &dst[..len as usize],
            "{path:?}"
        );
        count += 1;
    }
    eprintln!("COUNT resource {count}\nCOUNT literal {count}");
    host_controls();
    size_cases();
    gradle_cases();
    activity_host();
    for data in [
        "",
        "local/card",
        "quote\n\0$\\\t\u{7f}",
        "ß💡",
        r#"/next?label="$value"&path=\x&url=%s"#,
    ] {
        let s = data.as_bytes();
        bytes_case(
            "hex",
            s,
            hex(s).as_bytes(),
            "at_hex(s:,edit dst: dst.as_mut_slice())",
            true,
        );
        bytes_case(
            "protocol",
            s,
            literal(data).unwrap().as_bytes(),
            "at_literal(s:,edit dst: dst.as_mut_slice())",
            false,
        );
        bytes_case(
            "digest",
            s,
            digest(s).as_bytes(),
            "at_digest(data: s,resources: b\"\",marker: false,edit dst: dst.as_mut_slice())",
            true,
        );
        bytes_case(
            "release",
            s,
            release_class(s, Some(b"table")).as_bytes(),
            "at_digest(data: s,resources: b\"table\",marker: true,edit dst: dst.as_mut_slice())",
            true,
        );
    }
    for v in [
        None,
        Some(0),
        Some(1),
        Some(2147483646),
        Some(2147483647),
        Some(2147483648),
        Some(u32::MAX),
    ] {
        emit(
            "bound",
            b"",
            format!(
                "return at_bound(value: {},present: {})=={}",
                v.unwrap_or_default(),
                v.is_some(),
                bound(v)
            ),
        );
    }
    bytes_case(
        "args",
        b"",
        hello_link_args().join("\0").as_bytes(),
        "at_link_args(edit dst: dst.as_mut_slice())",
        false,
    );
    for (i, product) in [Product::Hello, Product::Reference].into_iter().enumerate() {
        for (apk, text) in [(false, product.package()), (true, product.apk_name())] {
            bytes_case(
                "product",
                b"",
                text.as_bytes(),
                &format!("at_product_text(product: {i},apk: {apk},edit dst: dst.as_mut_slice())"),
                false,
            );
        }
        let (manifest, activity, label) = templates(product);
        for (part, text) in [manifest, activity, label.to_string()].iter().enumerate() {
            bytes_case(
                "activity",
                b"",
                text.as_bytes(),
                &format!("at_activity(product: {i},part: {part},edit dst: dst.as_mut_slice())"),
                false,
            );
        }
    }
    for name in [
        "resources.arsc",
        "res/a/b.png",
        "res/layout/a.xml",
        "res/a/.png",
        "res/a/a.PNG",
        "res/drawable-hdpi/v.9.png",
        "res/a+b/audio.mp3",
        "res/a/png",
        "res//b.txt",
        "res/x/b/c.txt",
        "res/x/..",
        "res/x/b.exe",
        "o",
        "res/foo/a.ttf",
        "res/foo/b.otf",
        "res/foo/x.ogg",
        "res/foo/a.json",
        "res/raw/a.wav",
        "assets/a.png", "abcdx/f.png", "res/abc", "res/a-b", "res/drawable0/a.png", "res/a9/b.png",
        "res/a:/b.png", "res/a/b:.png", "res/a.b/c.png", "res/a@/c.png", "res/a/b.jpg", "res/a/b.jpeg",
        "res/a/b.webp", "res/a/b.gif", "res/a/b.txt", "res/0/1.png", "res/a/0.9.png", "res/a/b/", "res/",
    ] {
        let ok = resource_permitted(name);
        emit(
            "resource",
            name.as_bytes(),
            format!("return at_resource(s)=={ok}"),
        );
    }
}

fn size_cases() {
    use super::{ffi, Sizes};
    for mask in 0u32..128 {
        let value = |i: u32| if mask & (1 << i) != 0 { u64::MAX } else { 0 };
        let actual = Sizes {
            apk: value(0),
            library: value(1),
            dex: value(2),
            resources: value(3),
            plan: value(4),
            signature: value(5),
            zip_overhead: value(6),
        };
        let limit = Sizes {
            apk: 1,
            library: 2,
            dex: 0,
            resources: 4,
            plan: u64::MAX - 1,
            signature: 6,
            zip_overhead: 7,
        };
        let mut out = [0; 768];
        let m = actual.parts().map(|p| p.1);
        let c = limit.parts().map(|p| p.1);
        let n = ffi::at_size_text(&m, &c, &mut out).unwrap();
        let text = actual.check(limit).err().unwrap_or_default();
        assert_eq!(&out[..n as usize], text.as_bytes());
        let mut steps=String::from("var m: FixedArray[u64,7]=fixed_new()|var c: FixedArray[u64,7]=fixed_new()|var dst: FixedArray[u8,768]=fixed_new()");
        for i in 0..7 {
            let mut name = [0; 16];
            let j = ffi::at_part_name(i as u32, &mut name).unwrap();
            assert_eq!(&name[..j as usize], actual.parts()[i].0.as_bytes());
            steps += &format!("|m[{i}]=0x{:x}|c[{i}]=0x{:x}", m[i], c[i]);
        }
        if mask == 0 || mask == 127 || (mask as u32).is_power_of_two() {
            steps+="|return at_size_text(measured: m.as_slice(),ceiling: c.as_slice(),edit dst: dst.as_mut_slice())==as_i64(s.len) and dst.as_slice().eq_at(0,s)";
            emit("size_text", text.as_bytes(), steps);
        }
    }
    assert_eq!(ffi::at_preflight(0, true).unwrap(), 1);
}
