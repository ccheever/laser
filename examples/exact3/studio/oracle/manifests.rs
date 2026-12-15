// The same projection as the session host's private design_path, before
// the OS path join. The caller handles the app.forma fallback.
include!(concat!(env!("K_ABI"), "/studio.rs"));
fn main() {
    let mut seed = 0x1234abcdefu64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    let keys = ["forma", "fo\\u0072ma", "", "?", "other", "forma ", "𓆏"];
    let values = [
        "null",
        "[]",
        "false",
        "23",
        "-0.5e3",
        "true",
        "{}",
        "[0,{\"nested\":0}]",
        "\"app.forma\"",
        "\"\\u0000\"",
        "\"é/文\"",
        "\"a\\nb\"",
        "\"\\ud83d\\udccc\"",
        "\"\"",
        "\"\\u001f\"",
        "\"\\\\x\"",
    ];
    let mut count = 0;
    let mut selected = 0;
    for i in 0..1_000_000 {
        let mut s = String::from("{");
        for j in 0..(next() % 5) {
            if j != 0 {
                s.push(',');
            }
            let key = keys[next() % keys.len()];
            let v = values[next() % values.len()];
            s.push_str(&format!("\n \"{key}\" : {v}"));
        }
        s.push('}');
        let mut bytes = s.into_bytes();
        match i % 8 {
            0 => {
                let at = next() % bytes.len();
                bytes[at] = (i / 8) as u8;
            }
            1 => bytes.truncate(next() % bytes.len()),
            2 => bytes.push((i / 8) as u8),
            3 => bytes.extend_from_slice(b"\n "),
            _ => {}
        }
        let beside = next() % 2 != 0;
        let want = std::str::from_utf8(&bytes)
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok())
            .and_then(|v| Some(v.get("forma")?.as_str()?.to_owned()))
            .or_else(|| beside.then(|| "app.forma".to_owned()));
        let mut dst = vec![0; bytes.len().max(9)];
        let n = ffi::studio_path(&bytes, beside, &mut dst).unwrap();
        let got = (n >= 0).then(|| String::from_utf8(dst[..n as usize].to_vec()).unwrap());
        assert_eq!(want, got, "case {i} {bytes:?} beside {beside}");
        selected += usize::from(got.is_some());
        count += 1;
    }
    println!("{count} {selected}");
}
