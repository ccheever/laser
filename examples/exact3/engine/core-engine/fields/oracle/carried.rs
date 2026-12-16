mod fields {
    include!(env!("CE_CARRIED"));
}

fn carried() {
    use exact_core::scene_delta::StringProperty;
    use fields::*;
    for text in [
        "",
        "a",
        "Shift+",
        "Shift++",
        "Control+Shift+Meta+Alt+K\nKeyK\ntrue\nfalse",
        "Meta+ß\n\nfalse\ntrue",
        "Unknown+B",
        "Shift+Shift+A",
        "Enter\nEnter\nfalse",
        "a\nx",
        "a\n_\nfalse",
        "a\nX\nTrue",
        "a\n\nfalse\n",
        "a\n0\ntrue\ntrue\nnext",
        "\nCode\ntrue",
    ] {
        print!("keyboard\t{}", hex(text.as_bytes()));
        if let Some((key, exact_plan::Value::Record(row))) = parse_keyboard_event(text) {
            assert_eq!(row[0].as_str(), Some(&*key));
            let flags = [1, 2, 3, 4, 6, 7].iter().enumerate().fold(0, |f, (i, &j)| {
                f | ((row[j].as_bool().unwrap() as u32) << i)
            });
            print!(
                "\t{}\t{}\t{flags}",
                hex(key.as_bytes()),
                hex(row[5].as_str().unwrap().as_bytes())
            );
        }
        println!();
    }
    for text in [
        "",
        "a",
        "a/b:c",
        ":local",
        "hTTps://a",
        "c:foo",
        "foo+bar://",
        "a_b:z",
        "./path",
        "\u{e9}:s",
        "1-.:d",
    ] {
        let row = node(&[], &[(PropId::Src, text)]);
        let value = video_props(&row.properties).unwrap();
        assert_eq!(value.src, text);
        println!("source\t{}\t{}", hex(text.as_bytes()), value.flags);
    }
    for (tag, props) in [
        ("", None),
        ("a", None),
        ("模块", Some("")),
        ("view", Some("{\"id\":3}")),
    ] {
        let mut pairs = vec![(PropId::NativeViewModuleName, tag)];
        if let Some(s) = props {
            pairs.push((PropId::NativeViewProps, s));
        }
        let row = node(&[], &pairs);
        let payload = native_view_payload(&row.properties).unwrap_or_default();
        println!(
            "payload\t{}\t{}\t{}\t{}",
            hex(tag.as_bytes()),
            props.is_some(),
            hex(props.unwrap_or("").as_bytes()),
            hex(payload.as_bytes())
        );
    }
    for s in [
        "",
        "  ",
        "\u{a0}",
        "x",
        "lazy",
        "LAZY",
        "Lazy ",
        "mArkDown",
        "markdownx",
        "none",
        "top start",
        "end bottom",
        "top top",
        "left",
        "glass",
        "gray",
        "bordered",
        "clear-glass",
    ] {
        let row = node(
            &[],
            &[
                (PropId::AccessibilityKeyShortcuts, s),
                (PropId::Loading, s),
                (PropId::Markup, s),
                (PropId::SafeAreaExtend, s),
                (PropId::ButtonStyle, s),
            ],
        );
        let p = &row.properties;
        println!(
            "word\t{}\t{}\t{}\t{}\t{}\t{}",
            hex(s.as_bytes()),
            shortcut_prop(p).is_some(),
            image_is_lazy(p),
            markdown(p),
            image_edges(&row).unwrap(),
            button_policy(p)
        );
    }
    for (v, max) in [
        ("0.8", "2"),
        ("-1", "-1"),
        ("1", "0"),
        ("nan", "inf"),
        (" 2.3 ", "4.4"),
        ("bad", "5"),
        ("1e4", "1000"),
        ("0.9999995", "1"),
        ("1e39", "2"),
        ("1", "1e39"),
    ] {
        let row = node(&[(StringProperty::Value, v)], &[(PropId::Max, max)]);
        println!(
            "progress\t{v}\t{max}\t{}",
            progress_valued_state(&row.properties).unwrap().unwrap()
        );
    }
    for (lo, hi, step, val) in [
        ("", "", "", 0.5),
        ("0", "-0", "", 0.),
        ("-0", "0", "", 0.),
        ("-0", "-0", "", 0.),
        ("2", "1", "0", 9.),
        ("-2", "3", "Any", -5.),
        ("0", "1", ".6", 1.),
        ("0", "1", "1e-10", 0.123456789012),
        ("-3.5", "1.4", " .2 ", -2.6),
        ("NaN", "7", "-3", 6.6),
        ("1e-6", "1", "0.00000001", 0.12345678901),
        ("4", "inf", "any", 5.3),
        ("0", "9", "6", 9.),
        ("-1", "1", "0.5", f64::from_bits(0xfff8_0000_0000_0005)),
        ("-1", "1", "any", -0.0),
    ] {
        let row = node(
            &[],
            &[(PropId::Min, lo), (PropId::Max, hi), (PropId::Step, step)],
        );
        let (a, b, c) = range_bounds_from_props(&row.properties);
        let shown = sanitize_range_value(a, b, c, val);
        println!(
            "range\t{lo}\t{hi}\t{step}\t{}\t{}\t{}\t{}\t{}",
            val.to_bits(),
            a.to_bits(),
            b.to_bits(),
            c.unwrap_or_default().to_bits(),
            shown.to_bits()
        );
    }
    for s in [
        "",
        "plain",
        "**strong**",
        "[Link](https://test)",
        "é *t*",
        "a\n\nb",
        "[text](\x60\\)\x60",
        "http://YOUTUBE.com/shorts/dQw4w9WgXcQ>)[^b]",
        "\x60\x60 \n \x60\x60",
        "> \x60 a\n> \x60",
        "http://youtu.be/a)",
        "http://youtu.be/a(",
        "http://youtu.be/s<[^a]",
        "http://YOUTUBE.com/shorts/v>)[^b]",
        "\x60\x60\x60\r",
        "~~~\r",
        ">[](a\n>)",
        "> [t](u\n> \"title\")",
        ">[](\n><)",
        ">[)](\n>b )",
        "- [t](u\n  \"title\")",
        "[](\x60\\)\x60",
        "[a](<>\n\u{a0})",
        "[&](\n\u{a0}<)",
        "\x60\x60\x60~ ",
        "~~~\x60 \nbody\n~~~",
    ] {
        let text = markdown_text(s);
        println!(
            "md\t{}\t{}",
            hex(s.as_bytes()),
            if text.is_empty() {
                "-".to_owned()
            } else {
                hex(text.as_bytes())
            }
        );
    }
    for key in ["row", "row/", "row/x"] {
        match window(key) {
            Some((node, list, Ok(s))) => println!("window\t{key}\t{node}\t{list}\t{}", key.len()-s.len()),
            None => println!("window\t{key}\t-"),
            _ => unreachable!(),
        }
    }
    for key in [
        "gap/18446744073709551615",
        "gap/18446744073709551614",
        "gap/4294967295",
        "gap/0",
        "gap/+01",
    ] {
        let (_, _, Err(n)) = window(key).unwrap() else {
            panic!()
        };
        println!("ordinal\t{key}\t{n}");
    }
    for (r, c, v) in [
        (0f32, -0f32, -1f64),
        (-0., 0., -1.),
        (-0., -0., -1.),
        (0., 0., -1.),
        (10000., 10001., -1.),
        (10001., 10002., -1.),
        (1001., 1002., -1.),
        (0., 0., 9999.),
        (0., 0., 10000.),
        (0., 0., 10001.),
        (0., 0., -0.),
    ] {
        let (mode, gap) = spacing(3, 0, r.to_bits(), c.to_bits(), v, true);
        println!(
            "points\t{}\t{}\t{}\t{mode}\t{}",
            r.to_bits(),
            c.to_bits(),
            v.to_bits(),
            gap.to_bits()
        );
    }
    for n in [
        0.0,
        -0.0,
        1.0,
        4.3,
        1e-5,
        0.0001,
        -1.23e16,
        999999999999999.0,
        9_999_999_999_999_998.0,
        10_000_000_000_000_000.0,
        10_000_000_000_000_002.0,
        1.5e50,
        f64::INFINITY,
        f64::NAN,
        f64::MIN_POSITIVE,
    ] {
        println!("float\t{}\t{n:?}", n.to_bits());
    }
    let source = include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/core-engine/src/carried.rs"
    ));
    let fixtures = source
        .split("fn auto_glass_spacing_selects_gap")
        .nth(1)
        .unwrap();
    for line in fixtures
        .lines()
        .filter(|l| l.contains("testId=") && l.contains("glassGroup="))
    {
        let val = |key: &str| {
            line.split_once(key)
                .and_then(|(_, r)| r.split_whitespace().next())
                .unwrap()
        };
        let display = if line.contains("grid") {
            3
        } else if line.contains("block") {
            0
        } else {
            1
        };
        let direction = u32::from(line.trim_start().starts_with("column"));
        let (r, c) = if line.contains("row-gap=") {
            (val("row-gap="), val("column-gap="))
        } else {
            (val("gap="), val("gap="))
        };
        let group = val("glassGroup=");
        let v = if group.starts_with('"') {
            -1.0
        } else {
            fixtures
                .split_once(&format!("state {group} = "))
                .unwrap()
                .1
                .split_whitespace()
                .next()
                .unwrap()
                .parse::<f64>()
                .unwrap()
        };
        let r = r.parse::<i32>().unwrap() * 64;
        let c = c.parse::<i32>().unwrap() * 64;
        let (mode, gap) = spacing(display, direction, r as u32, c as u32, v, false);
        println!(
            "glass\t{display}\t{direction}\t{r}\t{c}\t{}\t{mode}\t{}",
            v.to_bits(),
            gap.to_bits()
        );
    }
}

fn side_vectors() {
    use exact_scene::{Side, Sides, Text};
    use fields::*;
    for (a, b, key) in [
        (0, 0, 1),
        (1, 0, 1),
        (0, 2, 1),
        (1, 2, 1),
        (1, 1, 1),
        (2, 2, 0),
        (1, 0, 2),
    ] {
        let set = |v: u32| {
            let mut s = Sides::default();
            if v > 0 {
                s.texts.insert(1, (Text::new(1), v.to_string()));
            }
            s
        };
        let read = |s: &Sides| s.texts.get(&1).map_or(0, |r| r.1.parse::<u32>().unwrap());
        let mut held = set(a);
        let now = set(b);
        let mut changes = Sides::default();
        let mut removed = vec![];
        let count = diff_node_sides(key, &held, &now, &mut changes, &mut removed);
        merge_sides(&mut held, now);
        let merged = read(&held);
        remove_table_key(&mut held, Text::TABLE as u32, key);
        let after = read(&held);
        remove_rows(&mut held, 1);
        println!(
            "side\t{}\t{a}\t{b}\t{key}\t{count}\t{}\t{}\t{merged}\t{after}\t{}",
            Text::TABLE as u32,
            read(&changes),
            removed.len(),
            read(&held)
        );
    }
}
