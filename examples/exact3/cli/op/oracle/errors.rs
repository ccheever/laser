fn error_vectors() {
    use std::os::unix::ffi::OsStringExt;
    let orig = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    println!("pub fn test_op_declared_type() -> bool:");
    let mut r = request(0);
    let mut cases = vec![
        Arg::Integer(i64::MIN),
        Arg::Integer(0),
        Arg::Integer(i64::MAX),
        Arg::String("\0\r\n\t\u{1}\u{300}\u{e0001}\"\\三".into()),
        Arg::Path(std::ffi::OsString::from_vec(vec![0x80, b'a', 0xf0, 0x90, 0x80]).into()),
    ];
    for arg in cases.drain(..) {
        let (tag, n, raw) = match &arg {
            Arg::Integer(n) => (3, *n, &[][..]),
            Arg::String(s) => (1, 0, s.as_bytes()),
            Arg::Path(p) => (2, 0, p.as_os_str().as_encoded_bytes()),
        };
        let mut data = vec![b'x'];
        data.extend_from_slice(raw);
        let input = format!(
            "b\"{}\"",
            data.iter()
                .map(|c| format!("\\x{c:02x}"))
                .collect::<String>()
        );
        r.args.insert("x", Some(arg));
        for mode in 4..=6 {
            if mode == tag + 3 {
                continue;
            }
            let err = std::panic::catch_unwind(|| match mode {
                4 => {
                    r.string("x");
                }
                5 => {
                    r.path("x");
                }
                _ => {
                    r.integer("x");
                }
            })
            .unwrap_err();
            let want = bytes(err.downcast_ref::<String>().unwrap());
            println!("\tif not op_selection_case(tag: {tag}, mode: {mode}, number: {n}, data: {input}, want: {want}): return false");
        }
    }
    println!("\treturn true");
    std::panic::set_hook(orig);
}
