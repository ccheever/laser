#[path = "abi/roundtrip.rs"]
mod binding;

fn main() {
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
    println!("seed 1133004 generated 1000000 invalid {bad}");
}
