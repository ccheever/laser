fn inject_demo_assets(html: &str, sri: &str) -> String {
    let mut b = vec![0; html.len() + sri.len() + 160];
    let n = route::ss_inject_demo_assets(html.as_bytes(), sri.as_bytes(), &mut b).unwrap();
    assert_ne!(n, u32::MAX);
    b.truncate(n as usize);
    String::from_utf8(b).unwrap()
}

fn read_request(stream: &mut TcpStream) -> Option<(String, String, BTreeMap<String, String>)> {
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    let mut text = Vec::new();
    let mut dir = vec![0u64; 5];
    loop {
        line.clear();
        reader.read_line(&mut line).ok()?;
        text.resize(dir[0] as usize + line.len(), 0);
        dir.resize(dir[1] as usize + 5, 0);
        match route::ss_request_line(line.as_bytes(), &mut text, &mut dir).ok()? {
            1 => continue,
            2 => break,
            _ => return None,
        }
    }
    let string = |s: u64| {
        let start = s as u32 as usize;
        std::str::from_utf8(&text[start..start + (s >> 32) as usize])
            .unwrap()
            .to_owned()
    };
    let headers = dir[5..3 + dir[1] as usize]
        .chunks_exact(2)
        .map(|v| (string(v[0]), string(v[1])))
        .collect();
    Some((string(dir[3]), string(dir[4]), headers))
}
fn write_response(
    stream: &mut TcpStream,
    status: &str,
    mime: &str,
    extra: &[(&str, &str)],
    body: &[u8],
) {
    let mut fields = vec![];
    let mut sizes = vec![];
    for &(k, v) in extra {
        for s in [k, v] {
            fields.extend(s.as_bytes());
            sizes.push(s.len() as u32);
        }
    }
    let mut b = vec![0; status.len() + mime.len() + fields.len() + extra.len() * 4 + 160];
    let n = route::ss_response_head(
        status.as_bytes(),
        mime.as_bytes(),
        &fields,
        &sizes,
        body.len() as u64,
        &mut b,
    )
    .unwrap();
    assert_ne!(n, 0);
    let _ = stream.write_all(&b[..n as usize]);
    let _ = stream.write_all(body);
    let _ = stream.flush();
}
