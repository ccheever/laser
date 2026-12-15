pub fn record() {
    use crate::geometry::Frame;
    use serde_json::json;
    let controls = super::lc_cases();
    let mut families = std::collections::BTreeSet::new();
    for (i, c) in controls.iter().enumerate() {
        let first = families.insert(c.family);
        let mut p = Page::default();
        p.push(&c.root);
        let effect = (controls.len() - 352..controls.len() - 345).contains(&i);
        let keyword = (controls.len() - 289..controls.len() - 181).contains(&i)
            && (i + 289 - controls.len()) % 12 == 0;
        if (first || effect || keyword || i % 61 == 0 || i + 1 == controls.len())
            && p.e.len() <= 500
            && p.p.len() <= 1024
            && p.x.len() <= 512
            && p.extra.len() <= 128
            && p.text.len() <= 1024
            && c.root.browser_html().len() <= 4096
        {
            println!(
                "{}",
                json!([
                    "page",
                    p.e,
                    p.p,
                    p.x,
                    p.extra,
                    p.text,
                    c.root.count(),
                    c.root.browser_html()
                ])
            );
        }
    }
    let start = controls.len() - 352;
    for (i, c) in controls[start..start + 63].iter().enumerate() {
        let Part::Box(n) = &c.root.parts[0] else {
            panic!()
        };
        let mut p = Page::default();
        p.push(n);
        let width = p.p[8];
        let height = p.p[14];
        let padding = p.p[32];
        let display = match p.p[1] {
            2 => 0,
            5 => 1,
            7 => 2,
            _ => panic!(),
        };
        let e = p.extra[0] - 3;
        println!(
            "{}",
            json!([
                "effect",
                i,
                [
                    display,
                    width,
                    height,
                    padding,
                    if e == 5 && p.extra[1] > 0 { 6 } else { e },
                    p.extra[1],
                    p.extra[2]
                ]
            ])
        );
    }
    for (i, c) in controls[start + 63..start + 351].iter().enumerate() {
        let parts: Vec<&str> = c.name.split_whitespace().collect();
        let nested = parts[0] == "nested";
        let dim = match parts[1] {
            "Width" => 0,
            "Height" => 1,
            "Basis" => 2,
            _ => panic!(),
        };
        let keyword = match parts[2] {
            "MinContent" => 1,
            "MaxContent" => 2,
            "FitContent" => 3,
            _ => panic!(),
        };
        let width = parts[3].parse::<i32>().unwrap();
        let axis = if nested {
            -1
        } else {
            (parts[0] == "Column") as i32
        };
        let text = if nested {
            3
        } else {
            match width {
                39 => 0,
                83 => 1,
                31 => 2,
                _ => panic!(),
            }
        };
        let factor = parts[parts.len() - if nested { 1 } else { 2 }]
            .parse::<i32>()
            .unwrap();
        let extra = if nested {
            parts[5] == "true"
        } else {
            parts.last() == Some(&"Stretch")
        };
        println!(
            "{}",
            json!([
                "keyword",
                i,
                [axis, dim, keyword, width, text, factor, extra as i32]
            ])
        );
    }
    for s in [
        "null",
        "true",
        "{}",
        "\"🧩\"",
        "[]",
        "[1,2,3,4,5]",
        "[0,1,2,3,4,5]",
        "[-2147483648,2147483647,0,0,0,0]",
        "[1,2,3,4,5,6,7]",
        "[1,2,3,4,5,null,7]",
        "[1.0]",
        "[-2147483649]",
        "[2147483648]",
        "[[1]]",
    ] {
        let value: serde_json::Value = serde_json::from_str(s).unwrap();
        let (code, row) = match super::client::frame(&value) {
            Ok(None) => (0, Vec::new()),
            Ok(Some(f)) => (1, [&f.rect[..], &f.scroll[..]].concat()),
            Err(e) => (
                match e.as_str() {
                    "browser frame was not an array" => -3,
                    "invalid layout unit in a browser frame" => -4,
                    "browser frame needs four coordinates and two extents" => -5,
                    _ => panic!(),
                },
                vec![],
            ),
        };
        println!("{}", json!(["client", value.to_string(), code, row]));
    }
    for units in [
        0u32,
        1,
        63,
        64,
        65,
        65535,
        65536,
        65537,
        65535 * 64,
        65536 * 64,
        u32::MAX,
    ] {
        let code = match std::panic::catch_unwind(|| super::families::size(units)) {
            Ok(property::Size::Px(n)) => i32::from(n),
            Ok(property::Size::Units(n)) => 65536 + i32::from(n),
            Err(_) => -1,
            _ => panic!(),
        };
        println!("{}", json!(["size", units, code]));
    }
    for v in [i32::MIN, -1, 0, 1, i32::MAX] {
        let frames = vec![None, Some(Frame::new([v, 2, -4, 0], [3, 8], None)), None];
        println!(
            "{}",
            json!([
                "write",
                [
                    0, 0, 0, 0, 0, 0, 0, 1, v, 2, -4, 0, 3, 8, 0, 0, 0, 0, 0, 0, 0
                ],
                super::tests::write_frames(&frames)
            ])
        );
    }
    for rev in [false, true] {
        for low in [-20, 0, 7] {
            for high in [19, 31, 37] {
                for content in [None, Some((-3, 6)), Some((2, 29)), Some((8, 60))] {
                    let n = super::read::axis_extent(rev, 31, [3, 5], [low, high], content);
                    println!("{}", json!(["axis", rev, low, high, content, n]));
                }
            }
        }
    }
}
