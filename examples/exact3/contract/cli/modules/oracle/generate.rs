#[path = "abi/roundtrip.rs"]
mod binding;

fn main() {
    unicode();
    colors();
    let mut count = 0;
    let mut invalid_utf8 = 0;
    let mut seed = 1133004u32;
    let mut words = vec![0; 16384];
    let mut dst = vec![0; 16384];
    let mut bad = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = seed >> 5;
        let s = match i % 13 {
            0 => format!(r#"{{"z":{},"\u0061":null,"a":{x}}}"#, x / 7),
            1 => format!(r#"{{"set":{{"state":"s{x}"}},"list":{{"state":"\n"}}}}"#),
            2 => format!(r#"{{"bounds":{{"x":{{"min":-{x}.3,"max":{x}e-9}}}}}}"#),
            3 => format!(r#"{{"shapeNames":["tools[].inputSchema","{x}",null]}}"#),
            4 => format!(r#"{{"":"\u{:04x}","handlers":"tools[].name"}}"#, x % 65536),
            5 => format!(r#"{{"declares":{{"items":"id{x}"}},"literal":["items"]}}"#),
            6 => format!(r#"[{x},-0,"é\t",true,false,null,{{}}]"#),
            7 => format!(" [\n{}{}{}\n]", "[".repeat(i % 12), x, "]".repeat(i % 12)),
            8 => format!("{x}e{}", (x % 740) as i32 - 400),
            9 => format!("{{\"id\":\n{x},}}"),
            10 => format!("{}0{}", "[".repeat(126 + i % 4), "]".repeat(126 + i % 4)),
            _ => format!("\"{x}\""),
        };
        let mut bytes = s.into_bytes();
        if i % 13 >= 11 {
            bytes[1] = (x & 255) as u8;
        }
        let valid = std::str::from_utf8(&bytes).is_ok();
        assert_eq!(
            binding::cli_modules_utf8(&bytes).unwrap(),
            valid,
            "utf8 case {i} {bytes:?}"
        );
        invalid_utf8 += usize::from(!valid);
        count += 1;
        let expected = serde_json::from_slice::<serde_json::Value>(&bytes)
            .ok()
            .map(|v| v.to_string());
        let n = binding::cli_modules_json(&bytes, &mut words, &mut dst).unwrap();
        assert_ne!(n, -1, "scratch short on {bytes:?}");
        if expected.is_none() {
            bad += 1;
        }
        let actual = (n >= 0).then(|| std::str::from_utf8(&dst[..n as usize]).unwrap());
        assert_eq!(actual, expected.as_deref(), "case {i} {bytes:?}");
    }
    println!("utf8 seed 1133004 generated {count} invalid {invalid_utf8}");
    println!("json seed 1133004 generated {count} invalid {bad}");
}

fn unicode() {
    let mut dst = [0; 16];
    let mut count = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let expected = format!("{:?}", c.to_string());
        let n = binding::cli_modules_debug(c as u32, &mut dst).unwrap() as usize;
        assert_eq!(
            &dst[..n],
            &expected.as_bytes()[1..expected.len() - 1],
            "debug U+{:04X}",
            c as u32
        );
        count += 1;
    }
    println!("debug scalars {count}");
}

fn colors() {
    let mut seed = 1133005u32;
    let mut rejected = 0;
    let mut count = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = seed >> 8;
        let (r, g, b) = (x >> 16, (x >> 8) & 255, x & 255);
        let text = match i % 12 {
            0 => format!("#{x:06x}"),
            1 => format!("\n#{seed:08X}\t"),
            2 => format!("#{:x}", x & 65535),
            3 => format!("rgb({r}, {g}, {b})"),
            4 => format!("rgba({b} {g} {r} / {b}%)"),
            5 => format!("hsl(-{x}.5deg, {r}%, {g}%)"),
            6 => format!("hwb({x}turn {r}% {g}% / .{b})"),
            7 => format!("rgb({r}, {g}%, {b}"),
            8 => format!("#{:03X}{}", x & 4095, char::from(r as u8)),
            9 => [
                "red",
                "ReD",
                "",
                "transparent",
                "currentColor",
                "rebeccapurple",
                "none",
                "rgb()",
            ][x as usize % 8]
                .to_owned(),
            10 => format!("rgb({r}e-8 {b}.0 {g}% / 50%)"),
            _ => format!("rgb({r},\n{g},\0{b})"),
        };
        let expected = exact_kernel_style::Color::parse(&text).is_some();
        let actual = binding::cli_modules_color(text.as_bytes()).unwrap();
        assert_eq!(actual, expected, "color case {i} {text:?}");
        rejected += usize::from(!actual);
        count += 1;
    }
    println!("color seed 1133005 generated {count} invalid {rejected}");
}
