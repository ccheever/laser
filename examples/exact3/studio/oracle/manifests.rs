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
        if i % 4096 == 0 {
            let depth = [0, 1, 2, 125, 126, 127, 128, 255][(i / 4096) % 8];
            bytes = format!(
                r#"{{"forma":"doc","nested":{}0{}}}"#,
                "[".repeat(depth),
                "]".repeat(depth)
            )
            .into_bytes();
        }
        let beside = next() % 2 != 0;
        let want = std::str::from_utf8(&bytes)
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok())
            .and_then(|v| Some(v.get("forma")?.as_str()?.to_owned()))
            .or_else(|| beside.then(|| "app.forma".to_owned()));
        let mut dst = vec![0; bytes.len().max(9)];
        let n = ffi::studio_path(&bytes, beside, &mut dst).unwrap();
        let got = (n >= 0)
            .then(|| String::from_utf8(dst[..usize::try_from(n).unwrap()].to_vec()).unwrap());
        assert_eq!(want, got, "case {i} {bytes:?} beside {beside}");
        selected += usize::from(got.is_some());
        count += 1;
    }
    let (revisions, valid) = revision_keys();
    println!("{count} {selected} {revisions} {valid}");
}

// The board's private revision key accepts exactly the session digest
// spelling. Any other cached spelling remains stale.
fn revision_keys() -> (usize, usize) {
    let mut state = 0x302ef47a33b_u64;
    let mut good = 0;
    let mut checked = 0;
    let mut board = [0_u64; 18];
    for i in 0..1_000_000 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let mut data = format!("{state:016x}").into_bytes();
        let pos = ((state >> 48) % 16) as usize;
        match i % 8 {
            0 => data[pos] = (i / 8) as u8,
            1 => data.truncate(pos),
            2 => data.push((i / 8) as u8),
            3 => data.make_ascii_uppercase(),
            4 => data[pos] = b"/:AZ`g+"[(i / 8) % 7],
            5 => data = vec![(i / 8) as u8; 16],
            _ => {}
        }
        let key = std::str::from_utf8(&data)
            .ok()
            .filter(|s| {
                s.len() == 16 && !s.starts_with('+') && !s.bytes().any(|b| b.is_ascii_uppercase())
            })
            .and_then(|s| u64::from_str_radix(s, 16).ok());
        let before = board;
        let ok = ffi::studio_new(&mut board, 1, 2, &data).unwrap();
        let actual = ok.then_some(board[8]);
        assert_eq!(key, actual, "revision {i} {data:?}");
        if !ok {
            assert_eq!(board, before, "failure published for {data:?}");
        }
        checked += 1;
        good += usize::from(ok);
    }
    (checked, good)
}
