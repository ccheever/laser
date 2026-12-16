fn display_path(mode: u32, values: [Option<&str>; 3]) -> Option<String> {
    let mut packet = crate::fp::Packet::new(3);
    for (i, s) in values.into_iter().enumerate() {
        let pos = s.map_or(u32::MAX, |x| packet.string(x));
        packet.put(i, pos);
    }
    let mut buf = vec![0; packet.0.len() + 10];
    let n = cli_k::cli_shown(&packet.0, mode, &mut buf).unwrap();
    if n == -4 {
        return None;
    }
    buf.truncate(n.try_into().unwrap());
    Some(String::from_utf8(buf).unwrap())
}

fn fp_place(b: &mut crate::fp::Packet, v: &Value) -> [u32; 5] {
    match (v["file"].as_str(), v["line"].as_u64(), v["col"].as_u64()) {
        (Some(f), Some(l), Some(c)) => [
            b.string(f),
            l as u32,
            (l >> 32) as u32,
            c as u32,
            (c >> 32) as u32,
        ],
        _ => [u32::MAX, 0, 0, 0, 0],
    }
}
