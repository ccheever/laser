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
    host_controls();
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
    ] {
        let ok = resource_permitted(name);
        emit(
            "resource",
            name.as_bytes(),
            format!("return at_resource(s)=={ok}"),
        );
    }
}
