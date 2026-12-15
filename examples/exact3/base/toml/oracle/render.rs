#![allow(dead_code)]
include!("cases.rs");
mod k {
    include!(env!("BINDINGS"));
}

const VALUES: &[&str] = &[
    "-0.0",
    "1.0",
    "0.00000000000000000001",
    "1e200",
    "-inf",
    "+nan",
    "-nan",
    "true",
    "false",
    "-9223372036854775808",
    "12:34",
    "23:59:60.0",
    "2000-01-01",
    "0000-02-29 12:34:56.0990Z",
    "1999-12-12t12:12-00:30",
    "1970-01-01T11:20:13+13:00",
    r#""\t\\r""#,
    r#""\u0000\r\n\b\f\e\ufeff""#,
    r#""\"\n'a\\z""#,
    r#""\"\"\"'''xyz\n\"\"\"\"""#,
    r#""\na\"\n""#,
    "'💡'",
    "''",
    "{}",
    "{b=1,a='x'}",
    "[]",
    "[{a=1},{}]",
    "[{x=[]},9,{}]",
    "{b={a={}},c=[{foo=1}]}",
    "[[],[{},{}]]",
];
fn generate(i: u64) -> String {
    let x = VALUES[i as usize % VALUES.len()];
    let name = ["'a.b'", "A", "_z", "'é'", r#""\n\"""#, "''", "'q\"'"][((i >> 10) % 7) as usize];
    let n = i >> 12;
    let mut s = format!("a={x}\n");
    match n % 7 {
        0 => s.push_str(&format!("{name}.z.k={n}")),
        1 => s.push_str(&format!("[[{name}]]\nx={n}\n[[{name}]]\n[{name}.deep]")),
        2 => s.push_str(&format!("f={:?}\nz={n}", f64::from_bits(i)).replace("NaN", "nan")),
        3 => s.push_str(&format!("z=[{{k={n}}},{{{name}={x}}}]")),
        4 => s.push_str(&format!("z={{ val = {n}, {name} = [{x}] }}")),
        5 => s.push_str(&format!("z=[{n}, {x}, {{ {name} = {x} }}]")),
        _ => s.push_str(&format!("[{name}]\na={n}\n[{name}.z]\nx={x}")),
    }
    s
}
fn expected(v: &Value, doc: bool) -> (i64, String) {
    if !doc {
        let s = v.to_string();
        return (s.len() as i64, s);
    }
    match toml::to_string(v) {
        Ok(s) => (s.len() as i64, s),
        Err(e) => {
            let s = e.to_string();
            (-(s.len() as i64), s)
        }
    }
}
fn check(s: &str, generated: bool) {
    let v = match toml::from_str::<Value>(s) {
        Ok(v) => v,
        Err(err) if generated => panic!("{s:?} {err}"),
        Err(_) => return,
    };
    let mut e = vec![0; 16 * (s.len() + 2)];
    let mut t = vec![0; s.len()];
    let used = k::base_toml_sorted(s.as_bytes(), &mut e, &mut t).unwrap();
    assert!(used > 0);
    let mut dst = vec![0; s.len() * 3 + 64];
    for (node, item) in std::iter::once((0, &v)).chain(
        v.as_table()
            .unwrap()
            .iter()
            .take(if generated { 2 } else { 4 })
            .map(|(key, item)| (k::base_toml_get(&e, &t, 0, key.as_bytes()).unwrap(), item)),
    ) {
        for doc in [false, true] {
            let (len, want) = expected(item, doc);
            if dst.len() < want.len() {
                dst.resize(want.len(), 0)
            }
            let got = k::base_toml_render(&e, &t, node, doc, &mut dst[..want.len()]).unwrap();
            if got != len || &dst[..want.len()] != want.as_bytes() {
                let p = dst
                    .iter()
                    .zip(want.bytes())
                    .position(|(&a, b)| a != b)
                    .unwrap_or(want.len())
                    .saturating_sub(25);
                panic!(
                    "input {:?} node {node} doc {doc} at {p}, got {got} {:?}, want {len} {:?}",
                    &s.chars().take(250).collect::<String>(),
                    String::from_utf8_lossy(&dst[p..dst.len().min(p + 100)]),
                    String::from_utf8_lossy(&want.as_bytes()[p..want.len().min(p + 100)])
                );
            }
        }
    }
}
fn literal(s: &str) -> String {
    s.as_bytes().iter().map(|b| format!("\\x{b:02x}")).collect()
}
fn real_files(root: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in root.read_dir().unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let ty = entry.file_type().unwrap();
        if ty.is_dir() && entry.file_name() != "target" && entry.file_name() != ".git" {
            real_files(&path, files);
        } else if ty.is_file() && path.extension().is_some_and(|e| e == "toml") {
            files.push(path);
        }
    }
}
fn main() {
    let arg = std::env::args().nth(1).unwrap();
    if arg == "vectors" {
        for i in 0..VALUES.len() * 2 {
            let s = generate((i as u64) * 420001);
            let v = toml::from_str::<Value>(&s).unwrap();
            let (len, child) = expected(&v["a"], true);
            println!("pub fn test_render_{i}() -> bool:\n\treturn bw_verify(s: b\"{}\", inline_text: b\"{}\", document: b\"{}\", child: b\"{}\", result: {len})",literal(&s),literal(&v.to_string()),literal(&toml::to_string(&v).unwrap()),literal(&child));
        }
        return;
    }
    for (_, b) in fixtures().into_iter().chain(boundaries()) {
        if let Ok(s) = std::str::from_utf8(&b) {
            check(s, false)
        }
    }
    let mut files = vec![];
    real_files(
        std::path::Path::new(&std::env::var("RUST_TREE").unwrap()),
        &mut files,
    );
    for p in files {
        if let Ok(s) = std::fs::read_to_string(p) {
            check(&s, false)
        }
    }
    let mut seed = 1081u64;
    let n = arg.parse::<usize>().unwrap();
    for _ in 0..n {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        check(&generate(seed), true)
    }
    println!("render documents {n} mismatch 0")
}
