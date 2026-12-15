include!(env!("DIAG_BINDINGS"));
#[allow(dead_code)]
mod original {
    include!("../src/main.rs");
    pub fn app(s: &str) -> serde_json::Value {
        match parse_app_target(s) {
            Ok(AppTarget::Named(n)) => serde_json::json!([n, null]),
            Ok(AppTarget::Path(n, p)) => serde_json::json!([n, p]),
            Err(Failure::Usage(id, m)) => serde_json::json!([id.name, m]),
            _ => panic!(),
        }
    }
    pub fn refuse(a: &[String]) -> serde_json::Value {
        match operation(a).unwrap_err() {
            Failure::Usage(id, m) => serde_json::json!([id.name, m]),
            _ => panic!(),
        }
    }
}
fn compare(mode: u32, bytes: &[u8], expected: &[u8]) {
    let mut b = [0; 1024];
    let mut t = [0; 4100];
    let mut seen = [0; 1028];
    let mut dst = [0; 4096];
    let n = ffi::at_diagnostics(mode, bytes, &mut b, &mut t, &mut seen, &mut dst).unwrap();
    assert_eq!(
        dst.get(..n as usize),
        Some(expected),
        "mode {mode} input {:?} got {:?} expected {:?}",
        String::from_utf8_lossy(bytes),
        String::from_utf8_lossy(&dst[..(n as usize).min(dst.len())]),
        String::from_utf8_lossy(expected)
    );
}
fn main() {
    let mut state = 904189u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state
    };
    let parts = [
        "",
        ".",
        "..",
        "/",
        "\\",
        "a",
        "/",
        ".contract",
        "\t",
        "\n",
        "\0",
        "\x0c",
        "\u{200b}",
        "\u{3000}",
        "é",
        "\u{301}",
        "🚆",
        "\"",
        "'",
        " /",
        "x/../",
        "λ",
        "foó",
        " ",
    ];
    let flags = [
        "development",
        "reference",
        "core",
        "core-seed",
        "tier2",
        "--ibex-carrier",
        "--app",
    ];
    let mut count = 0;
    for i in 0..1_000_000u32 {
        let mut s = String::new();
        for _ in 0..(next() >> 28) {
            s.push_str(parts[next() as usize % parts.len()]);
        }
        if i % 5 == 0 {
            s.push(char::from_u32(next() % 0x110000).unwrap_or('!'))
        }
        if i % 7 == 0 {
            s.push_str(".contract")
        }
        compare(
            31,
            &serde_json::to_vec(&[&s]).unwrap(),
            &serde_json::to_vec(&original::app(&s)).unwrap(),
        );
        // The sentinel flag always refuses. Even when consumed as an app
        // value, the following unknown flag prevents a real product job.
        let mut a = vec![
            "build".to_owned(),
            if i % 2 == 0 { "device" } else { "simulator" }.to_owned(),
        ];
        for _ in 0..(next() >> 29) {
            let flag = flags[next() as usize % flags.len()];
            a.push(flag.into());
            if flag == "--app" {
                a.push(s.clone())
            }
        }
        a.extend(["-invalid".into(), format!("bad{i}")]);
        compare(
            30,
            &serde_json::to_vec(&a).unwrap(),
            &serde_json::to_vec(&original::refuse(&a)).unwrap(),
        );
        let mut raw = [0u8; 32];
        for byte in &mut raw {
            *byte = (next() >> 24) as u8
        }
        let raw = &raw[..(next() as usize % 33)];
        let mut out = [0; 96];
        let n = ffi::at_lossy(raw, &mut out).unwrap();
        assert_eq!(
            &out[..n as usize],
            String::from_utf8_lossy(raw).as_bytes(),
            "{raw:?}"
        );
        count += 1;
    }
    println!("{{\"app\":{count},\"command\":{count},\"lossy\":{count}}}");
}
