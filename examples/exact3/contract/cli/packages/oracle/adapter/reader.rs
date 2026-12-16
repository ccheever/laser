pub(super) fn query(op: u32, src: &[u8], arg: &str) -> Result<Vec<u8>, String> {
    let mut size = src.len().clamp(128, u32::MAX as usize);
    loop {
        let mut words = vec![0; size];
        let mut bytes = vec![0; size];
        let mut output = vec![0; size];
        let n = cli_k::reader::cli_package_query(
            op, src, arg.as_bytes(), &mut words, &mut bytes, &mut output
        ).unwrap();
        if n == -1 && size < u32::MAX as usize {
            size = size.saturating_mul(2).min(u32::MAX as usize);
            continue;
        }
        assert!(n > 0, "package transport {op} returned {n}");
        crate::pkg_trace::record(if op == 2 { "dependencies" } else { "standard" }, 1);
        output.truncate(n as usize);
        let status = output.remove(0);
        match status {
            0 => return Ok(output),
            1 => return Err(String::from_utf8(output).unwrap()),
            2 => panic!("{}", String::from_utf8(output).unwrap()),
            _ => panic!("invalid package reply"),
        }
    }
}

pub(super) fn names(op: u32, src: &[u8], arg: &str) -> Vec<String> {
    let data = query(op, src, arg).unwrap();
    let mut rest = data.as_slice();
    let mut items = Vec::new();
    while !rest.is_empty() {
        let len = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        let (item, tail) = rest[4..].split_at(len);
        items.push(std::str::from_utf8(item).unwrap().to_owned());
        rest = tail;
    }
    items
}
