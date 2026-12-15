fn literal(bytes: &[u8]) -> String {
    let hex: String = bytes.iter().map(|b| format!("\\x{b:02x}")).collect();
    format!("b\"{hex}\"")
}
fn frames(raw: &[u8], show: bool) {
    let mut r = Reader {
        stream: Stream,
        closed: false,
        read_buf: raw.to_vec(),
    };
    let result = r.poll_read();
    let outer = if let Some(frame) = result.first() {
        4 + frame.len() as u64
    } else if r.closed {
        3
    } else {
        0
    };
    let inner = match header(raw) {
        Ok(end) => end as u64,
        Err(e) if e == "truncated control frame" => 1,
        Err(e) if e == "control frame header exceeds body" => 2,
        _ => panic!(),
    };
    for (flag, n) in [(true, inner), (false, outer)] {
        #[cfg(linked)]
        assert_eq!(
            ffi::tui_build_frame(raw, flag).unwrap(),
            n,
            "{raw:?} {flag}"
        );
        if show {
            println!(
                "\tif tui_build_frame(raw: {},inner: {flag})!={n}: return false",
                literal(raw)
            )
        }
    }
}
fn names(raw: &[u8], show: bool) {
    let (watch, embed) = match std::str::from_utf8(raw) {
        Err(_) => (0, u32::MAX),
        Ok(s) => {
            let filter = if should_skip_dir_name(s) {
                2
            } else {
                u32::from(is_watched_ts_file(Path::new(s)))
            };
            let (src, mount) = parse_embed_spec(s);
            assert_eq!(mount.as_deref(), s.get(src.as_os_str().len() + 1..));
            (filter, src.as_os_str().len() as u32)
        }
    };
    #[cfg(linked)]
    {
        assert_eq!(ffi::tui_build_watch(raw).unwrap(), watch, "{raw:?}");
        assert_eq!(ffi::tui_build_embed(raw).unwrap(), embed, "{raw:?}");
    }
    if show {
        println!(
            "\tif tui_build_watch(raw: {})!={watch}: return false",
            literal(raw)
        );
        println!(
            "\tif tui_build_embed(raw: {})!={embed}: return false",
            literal(raw)
        );
    }
}
fn main() {
    let suffix = [
        "", ".ts", ".tsx", ".js", ".json", ".mjs", ".cjs", ".d.ts", ".swp", ".tmp", "~", ".TS",
        "=a=b", "=x",
    ];
    if std::env::args().nth(1).is_some() {
        let mut x = 0x9a8b53423u64;
        let mut count = 0;
        for i in 0..1_000_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let mut raw = Vec::from(x.to_le_bytes());
            raw.extend_from_slice(&i32::to_le_bytes(i));
            let size = match x % 6 {
                0 => x as u32,
                1 => 33554432 + ((x >> 16) % 3) as u32 - 1,
                _ => (x >> 17) as u32 % 10,
            };
            raw[..4].copy_from_slice(&size.to_le_bytes());
            frames(&raw[..(x >> 32) as usize % 13], false);
            let mut s = format!(
                "{}{x:x}{}",
                [".", "#", "λ", "=", "q"][(x % 5) as usize],
                suffix[(x >> 8) as usize % suffix.len()]
            )
            .into_bytes();
            if x % 13 == 0 {
                s[0] = 255
            }
            names(&s, false);
            count += 1;
        }
        println!(r#"{{"outer":{count},"header":{count},"watch":{count},"embed":{count}}}"#);
        return;
    }
    println!("pub fn test_tui_build_frames() -> bool:");
    frames(&[0; 4], true);
    for i in 0..4 {
        frames(&[1, 2, 3][..i], true)
    }
    for n in [
        0u32,
        1,
        2,
        3,
        4,
        256,
        65536,
        1 << 24,
        33554431,
        33554432,
        33554433,
        u32::MAX,
    ] {
        let mut raw = n.to_le_bytes().to_vec();
        raw.extend([1, 2, 3]);
        frames(&raw, true)
    }
    println!("\treturn true\n\npub fn test_tui_build_names() -> bool:\n\tfacets fuel");
    for name in [
        ".git",
        "target",
        "node_modules",
        "dist",
        "build",
        ".next",
        ".turbo",
        "a.tsx",
        "#a.ts",
        ".x.js",
        "a..ts",
        "a.ts~",
        "a.d.ts",
        "=a",
        "a=b=c",
        "x=",
        "",
    ] {
        names(name.as_bytes(), true)
    }
    for ext in suffix {
        names(format!("δ{ext}").as_bytes(), true)
    }
    names(&[255], true);
    println!("\treturn true");
    for count in 0..=3 {
        println!("\npub fn test_tui_build_opts_{count}() -> bool:");
        for f in 0..16 {
            let (dev, out, kernel, watch) = (f & 1 != 0, f & 2 != 0, f & 4 != 0, f & 8 != 0);
            let result = validation(
                dev,
                out.then_some(()),
                &vec![(); count],
                &vec![(); kernel as usize],
                watch,
            );
            let n = match result.as_ref().map_err(String::as_str) {
                Ok(_) => 0,
                Err("expected <terminal.contract> and <app.ts>") => 1,
                Err("missing -o <out-bin>") => 2,
                Err("--kernel is only supported in `exact-tui-build dev` mode") => 3,
                Err("--kernel cannot be combined with --no-watch") => 4,
                _ => panic!(),
            };
            #[cfg(linked)]
            assert_eq!(
                ffi::tui_build_options(count as u64, dev, out, kernel, watch).unwrap(),
                n
            );
            println!(
                "\tif tui_build_options(count: {count},dev: {dev},output: {out},kernel: {kernel},watch: {watch})!={n}: return false"
            );
        }
        println!("\treturn true");
    }
}
