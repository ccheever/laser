fn requests() {
    let mut files = BTreeMap::new();
    for (key, val) in [
        ("z", &b"\xff"[..]),
        ("a\\b", b"old"),
        ("a", b""),
        ("", b"0"),
        ("a/b", b"</head>"),
    ] {
        files.insert(key.replace('\\', "/"), val.to_vec());
    }
    for key in ["a/b", "z"] {
        let raw = files.get_mut(key).unwrap();
        if let Ok(html) = std::str::from_utf8(raw) {
            *raw = inject_demo_assets(html, "S").into_bytes();
        }
    }
    for (i, name) in ["a/b", "z", "a", "", "x", "a\\b", "aa", "zz"]
        .iter()
        .enumerate()
    {
        let want = files.get(*name);
        test(
            "siteindex",
            i,
            format!(
                "ss_check_siteindex(key: {},want: {},html: {},hit: {})",
                bytes(name.as_bytes()),
                bytes(want.map(Vec::as_slice).unwrap_or_default()),
                bytes(&files["a/b"]),
                want.is_some()
            ),
        );
    }
    for (i, n) in [0, 1, 55, 56, 63, 64, 65, 128].into_iter().enumerate() {
        let js: Vec<u8> = (0..n).map(|v| (v * 173) as u8).collect();
        let expected = format!("sha256-{}", sha256_b64(&js));
        test(
            "integrity",
            i,
            format!(
                "ss_check_integrity(js: {},expected: {})",
                bytes(&js),
                bytes(expected.as_bytes())
            ),
        );
    }
    for (i, s) in [
        "",
        "GET",
        "\n",
        "POST / HTTP/1.1\r\n\r\nignored",
        " Λ\u{2003}/?α=β\u{a0}HTTP\n",
        "GET /\nA:1\nZ:2\na:3\n",
        "GET   /api/action\n  Host : localhost:8000  \n: empty\nBad\n\r\n",
        "PUT /ok\nx:  \nA: 1\n\t\u{3000}\n",
        "POST /api/action?a=x\nX: \t\u{3000}€\n B:z\na:2\nC:x:y\n\n",
    ]
    .into_iter()
    .enumerate()
    {
        let mut expected = Vec::new();
        if let Some((method, target, headers)) = read_request(s.as_bytes()) {
            for val in [method, target]
                .into_iter()
                .chain(headers.into_iter().flat_map(|(k, v)| [k, v]))
            {
                expected.extend(val.as_bytes());
                expected.push(0)
            }
        }
        test(
            "request",
            i,
            format!(
                "ss_check_request(input: {},expected: {})",
                bytes(s.as_bytes()),
                bytes(&expected)
            ),
        );
    }
    for (i, (status, mime, extra, size)) in [
        ("200 OK", "text/plain", vec![], 0),
        (
            "404 Not Found",
            "text/html",
            vec![("Host", "localhost")],
            345,
        ),
        (
            "201 Created",
            "application/json",
            vec![("A", "b"), ("A", "C"), ("x", "y")],
            19,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut result = vec![];
        write_response(&mut result, status, mime, &extra, &vec![1; size]);
        result.truncate(result.len() - size);
        let mut sizes = vec![];
        let mut fields = vec![];
        for (key, val) in extra {
            for s in [key, val] {
                sizes.push(s.len() as u8);
                fields.extend(s.as_bytes());
            }
        }
        test("reply",i,format!("ss_check_response(status: {},mime: {},fields: {},sizes: {},len: {size},expected: {})",bytes(status.as_bytes()),bytes(mime.as_bytes()),bytes(&fields),bytes(&sizes),bytes(&result)));
    }
    for (i, (html, sri)) in [
        ("", ""),
        ("no head", "hash"),
        ("<head>🌎</head>post</head>", "sha512-x"),
        ("</head>", ""),
    ]
    .into_iter()
    .enumerate()
    {
        let result = inject_demo_assets(html, sri);
        test(
            "inject",
            i,
            format!(
                "ss_check_inject(html: {},sri: {},expected: {})",
                bytes(html.as_bytes()),
                bytes(sri.as_bytes()),
                bytes(result.as_bytes())
            ),
        );
    }
}
