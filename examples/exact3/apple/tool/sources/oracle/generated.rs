#![allow(dead_code)]
include!("images.in");
mod port {
    include!(env!("AT_SOURCES_ABI"));
}

fn main() {
    let header = include_str!(concat!(env!("RUST_TREE"), "/apple/include/Session.h"));
    let mut dst = vec![0u8; header.len() * 4];
    let mut seed = 0xc73b445au32;
    let mut totals = [0u32; 3];
    for n in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut source = Vec::new();
        if n % 128 == 0 {
            source.extend_from_slice(header.as_bytes());
        } else if seed & 1 != 0 {
            source.extend_from_slice(b"void exact_snapshot_grid_update(int);");
        }
        let eol = ["\n", "\r\n", "\r", ""][((seed >> 8) & 3) as usize];
        let prefix =
            ["exact_snapshot_", "exact_revision_", "exact_", ""][((seed >> 10) & 3) as usize];
        let suffix = ["_header", "_view", "π", "", "_header_header"][(seed as usize >> 12) % 5];
        let tag = format!("v{seed:x}{suffix}");
        let name = format!("{prefix}{tag}");
        let args =
            ["()", "(void (**fn)(int))", "(\n\t", ";", "((()))", ""][((seed >> 16) % 6) as usize];
        let text = format!("{eol}void *{name}{args} /* *exact_images_{tag} */;");
        source.extend_from_slice(text.as_bytes());
        if seed & 8 != 0 {
            source.extend_from_slice(text.as_bytes());
        }
        if seed & 32 != 0 {
            source.push((n >> 6) as u8);
        }
        if seed & 64 != 0 {
            source.extend_from_slice(b";\r\n");
        }
        if n % 2048 == 0 {
            source.extend_from_slice(&[b'x'; 4096]);
        }
        let mut status = [99];
        let expected = std::str::from_utf8(&source).ok().map(images::api);
        for swift in [false, true] {
            let (code, answer) = match &expected {
                Some(Ok((c, s))) => (0, if swift { s.clone() } else { c.clone() }),
                Some(Err(e)) => (1, e.to_string()),
                None => (2, String::new()),
            };
            status[0] = 99;
            let len = port::at_sources_image_api(&source, swift, &mut status, &mut dst).unwrap();
            if status[0] != code
                || len != answer.len() as i64
                || !dst.starts_with(answer.as_bytes())
            {
                panic!("case {n} seed {seed:x} swift={swift} input={} status={status:?} expected={code} len={len} wanted={answer:?}",hex(&source));
            }
            if !swift {
                totals[code as usize] += 1;
            }
        }
    }
    println!(
        "{}",
        serde_json::json!({"seed":"c73b445a","inputs":1000000,"outputs":2000000,
        "success":totals[0],"refusal":totals[1],"invalid_utf8":totals[2]})
    );
}
