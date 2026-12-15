// Appended to an otherwise byte-identical lib.rs in the build directory to
// sample private readings and graph state without modifying the crate.
fn quote(s: &str) -> String {
    format!(
        "b\"{}\"",
        s.bytes().map(|b| format!("\\x{b:02x}")).collect::<String>()
    )
}
fn begin(name: &str) {
    println!("pub fn test_{name}() -> bool:");
}
fn stats(i: usize, root: PathBuf) {
    let m = Machine {
        root,
        history: Default::default(),
    };
    let Value::Record(v) = m.stats() else {
        panic!()
    };
    begin(&format!("stats_{i}"));
    println!("\tvar r: FixedArray[u64, 243]=fixed_new()\n\tvar b: FixedArray[u8, 1024]=fixed_new()\n\tvar f: FixedArray[u64, 9]=fixed_new()");
    let files = [
        "proc/cpuinfo",
        "proc/loadavg",
        "proc/meminfo",
        "proc/meminfo",
        "proc/uptime",
        "sys/class/thermal/thermal_zone0/temp",
        "proc/sys/kernel/hostname",
    ];
    let labels = [
        "cpu",
        "load",
        "total_file",
        "available_file",
        "uptime",
        "thermal",
        "hostname",
    ];
    let input = labels
        .iter()
        .zip(files)
        .map(|(k, path)| format!("{k}: {}", quote(&m.read(path))))
        .collect::<Vec<_>>()
        .join(", ");
    println!("\tif not panel_stats({input}, edit ring: r.as_mut_slice(), edit dst: b.as_mut_slice(), edit fields: f.as_mut_slice()): return false");
    let mut s = String::new();
    for (j, ix) in [0, 2, 4, 5, 7, 8].into_iter().enumerate() {
        s += v[ix].as_str().unwrap();
        println!("\tif f[{j}]!={}: return false", s.len());
    }
    for (j, ix) in [1, 3, 6].into_iter().enumerate() {
        println!(
            "\tif f[{}]!={}: return false",
            6 + j,
            v[ix].as_number().unwrap().to_bits()
        );
    }
    println!(
        "\treturn base_compare(a: b.as_slice().take({}), b: {})==0 and r[3]==f[7] and r[4]==f[8]",
        s.len(),
        quote(&s)
    );
    for (j, name) in ["load-history", "memory-history"].into_iter().enumerate() {
        picture(
            &format!("pic_{i}_{j}"),
            &mut m.history.borrow_mut(),
            name,
            &[(v[3].as_number().unwrap(), v[6].as_number().unwrap())],
        );
    }
}
fn picture(label: &str, h: &mut History, s: &str, rows: &[(f64, f64)]) {
    let p = h.picture(s).unwrap();
    assert!(h.picture(s).is_none());
    let digest = p
        .pixels
        .iter()
        .fold(0u32, |h, &x| h.wrapping_mul(16777619) ^ x);
    begin(label);
    println!(
        "\tvar r: FixedArray[u64, 243]=fixed_new()\n\tvar p: FixedArray[u32, 6240]=fixed_new()"
    );
    for (b, f) in rows {
        println!(
            "\tif not panel_add(edit ring: r.as_mut_slice(), busy: {}, full: {}): return false",
            b.to_bits(),
            f.to_bits()
        );
    }
    println!("\tif panel_picture(edit ring: r.as_mut_slice(), source: b\"{s}\", edit pixels: p.as_mut_slice())!={}: return false",p.pixels.len());
    println!("\tvar h: u32=0\n\tfor i in 0..<6240: h=(h*%16777619)^p[i]\n\treturn h=={digest} and panel_picture(edit ring: r.as_mut_slice(), source: b\"{s}\", edit pixels: p.as_mut_slice())==0");
}
fn socket_case(i: usize, keyboard: bool, title: &str, text: &str, status: &str, body: &str) {
    use std::io::{BufRead, BufReader, Write};
    let path = PathBuf::from(format!("{}.sock", std::process::id()));
    let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
    let response = format!("{status}\r\nContent-Type: application/json\r\n\r\n{body}\n");
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut r = BufReader::new(&stream);
        let mut req = String::new();
        while !req.ends_with("\r\n\r\n") {
            assert!(r.read_line(&mut req).unwrap() > 0);
        }
        stream.write_all(response.as_bytes()).unwrap();
        req
    });
    let answer = if keyboard {
        flipper::type_text(&path, title, text)
    } else {
        flipper::leave(&path).map(|_| Some(String::new()))
    };
    let request = server.join().unwrap();
    std::fs::remove_file(path).unwrap();
    let (n, got) = match answer {
        Ok(Some(s)) => (s.len() as i64, s),
        Ok(None) => (-2, String::new()),
        Err(s) if s.contains("answered POST") => (-5, String::new()),
        Err(_) => (-1, String::new()),
    };
    begin(&format!("post_{i}"));
    println!(
        "\tvar req: FixedArray[u8, {}]=fixed_new()\n\tvar b: FixedArray[u8, 128]=fixed_new()",
        request.len()
    );
    println!("\tif panel_request(keyboard: {keyboard}, title: {}, text: {}, edit dst: req.as_mut_slice())!={}: return false",quote(title),quote(text),request.len());
    println!(
        "\tif base_compare(a: req.as_slice(), b: {})!=0: return false",
        quote(&request)
    );
    println!("\tif panel_reply(keyboard: {keyboard}, status: {}, body: {}, edit dst: b.as_mut_slice())!={n}: return false",quote(&(status.to_owned()+"\r\n")),quote(&(body.to_owned()+"\n")));
    println!(
        "\treturn base_compare(a: b.as_slice().take({}), b: {})==0",
        got.len(),
        quote(&got)
    );
}
fn main() {
    stats(
        0,
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/machine"),
    );
    let dir = PathBuf::from("samples");
    std::fs::create_dir_all(dir.join("proc")).unwrap();
    for (i, load) in [
        "0.42 0.30 0.25 1/123 4567\n",
        "1.75 0.90 0.40 2/124 4570\n",
        "",
        "oops",
        "-0.50",
    ]
    .into_iter()
    .enumerate()
    {
        std::fs::write(dir.join("proc/loadavg"), load).unwrap();
        stats(i + 1, dir.clone());
    }
    let dir = PathBuf::from("more");
    std::fs::create_dir_all(dir.join("proc/sys/kernel")).unwrap();
    std::fs::create_dir_all(dir.join("sys/class/thermal/thermal_zone0")).unwrap();
    std::fs::write(dir.join("proc/sys/kernel/hostname"), "\u{2003}λ\n").unwrap();
    std::fs::write(
        dir.join("proc/meminfo"),
        "MemTotal: 2560\nMemAvailable: 4096\n",
    )
    .unwrap();
    for (i, (secs, deg)) in [
        ("59.99", "46500"),
        ("3600", "-1500"),
        ("86400", "oops"),
        ("18446744073709551616", "1e25"),
    ]
    .into_iter()
    .enumerate()
    {
        std::fs::write(dir.join("proc/uptime"), secs).unwrap();
        std::fs::write(dir.join("sys/class/thermal/thermal_zone0/temp"), deg).unwrap();
        stats(i + 6, dir.clone());
    }
    // Keep the first, empty key ahead of the duplicate. Lower and upper
    // neighbors cover the minimum prefix lengths and actual line starts.
    let dir = PathBuf::from("boundaries");
    std::fs::create_dir_all(dir.join("proc")).unwrap();
    for (i, (cpu, load, key)) in [
        ("processor\nmodel name\t: processor\n", "1", "MemAvailable:"),
        ("processor\nprocessor\n", "1", "MemAvailable"),
        ("processor\n processorX\n", "-0", "MemAvailable: "),
        (
            "processor\nprocessorX\n",
            "\x0c1\x0c2",
            "MemAvailable: 512 kB",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        std::fs::write(dir.join("proc/cpuinfo"), cpu).unwrap();
        std::fs::write(dir.join("proc/loadavg"), load).unwrap();
        std::fs::write(
            dir.join("proc/meminfo"),
            format!("MemTotal: 2048 kB\n{key}\nMemAvailable: 1024 kB\n"),
        )
        .unwrap();
        stats(i + 10, dir.clone());
    }
    let mut h = History::default();
    let mut seed = 42u32;
    let mut rows = vec![];
    for _ in 0..125 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = f64::from(seed % 120) / 100.;
        h.add(x, 1. - x);
        rows.push((x, 1. - x));
    }
    picture("wrap", &mut h, "load-history", &rows);
    for (i, s) in ["Add IP address", "Name", "192.0.2.1", "-._~&/?%é✨\0", ""]
        .into_iter()
        .enumerate()
    {
        let value = flipper::encoded(s);
        begin(&format!("encoded_{i}"));
        println!("\tvar b: FixedArray[u8, {}]=fixed_new()\n\treturn panel_encode(s: {}, edit dst: b.as_mut_slice())=={} and base_compare(a: b.as_slice().take({}), b: {})==0",value.len().max(1),quote(s),value.len(),value.len(),quote(&value));
    }
    for (i, body) in [
        r#"{"text":"a\"b\\c"}"#,
        r#"{"text":null}"#,
        "{}",
        r#"{"text" : 0}"#,
        "{\"text\": \u{2003}\"✨\"}",
        r#"{"text":"unfinished\"#,
        r#"{"text":1}"#,
        r#"{"text":""}"#,
    ]
    .into_iter()
    .enumerate()
    {
        let (n, s) = match flipper::string_field(body, "text") {
            Some(Some(s)) => (s.len() as i64, s),
            Some(None) => (-2, String::new()),
            None => (-1, String::new()),
        };
        begin(&format!("field_{i}"));
        println!("\tvar b: FixedArray[u8, 64]=fixed_new()\n\treturn panel_field(body: {}, key: b\"text\", edit dst: b.as_mut_slice())=={n} and base_compare(a: b.as_slice().take({}), b: {})==0",quote(body),s.len(),quote(&s));
    }
    let ok = "HTTP/1.1 200 OK";
    socket_case(
        0,
        true,
        "Add IP address",
        "192.0.2.1",
        ok,
        r#"{"text":"a\"b\\c"}"#,
    );
    socket_case(1, true, "Name", "", ok, r#"{"text":null}"#);
    socket_case(2, false, "", "", ok, "{}");
    socket_case(3, true, "é", "&", "HTTP/1.1 404 Gone", "{}");
    socket_case(4, true, "é", "&", ok, "{}");
    begin("panel_config");
    println!(
        "\tif panel_config(0)!={} or panel_config(1)!={}: return false",
        flipper::PANEL.0,
        flipper::PANEL.1
    );
    for (i, (code, key)) in flipper::KEYS.iter().enumerate() {
        let tag = [
            "Arrow(Up)",
            "Arrow(Down)",
            "Arrow(Left)",
            "Arrow(Right)",
            "Ok",
            "Back",
            "Named(\"Escape\")",
            "Named(\"x\")",
            "Named(\"c\")",
            "Named(\"v\")",
            "Named(\"b\")",
        ]
        .iter()
        .position(|&s| s == format!("{key:?}"))
        .unwrap()
            + 1;
        println!(
            "\tif panel_config({})!={}: return false",
            i + 2,
            code + 256 * tag as u32
        );
    }
    println!("\treturn panel_config({})==0", flipper::KEYS.len() + 2);
}
