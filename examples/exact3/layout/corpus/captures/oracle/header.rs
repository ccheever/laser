pub fn lc_headers() {
    for (i, &corpus) in CORPORA.iter().enumerate() {
        let a = "one\ntwo";
        let b = "é\t";
        let value = generation(a, b);
        let dev = format!("{}\n{a}", header(corpus, Set::Development, &value));
        let held = format!("{}\n{b}", header(corpus, Set::HeldOut, &value));
        println!("{}", serde_json::json!(["pair", i, dev, held, value]));
    }
}

pub fn lc_rows() {
    let c = crate::ranges::LEGACY;
    let seed = 0;
    let digest = document_digest(c, &generate(seed));
    let dev = fs::read_to_string(path(c, Set::Development)).unwrap();
    let line = dev.lines().nth(1).unwrap();
    for a in [
        String::new(),
        "1\n".into(),
        "0\tinvalid\n".into(),
        format!("0\t{digest}"),
        format!("0\t{digest}\t-\n"),
        format!("0\t{digest}\t1,2\r\n"),
        format!("{line}\r\n"),
    ] {
        let identity = generation(&a, "");
        let d = format!("{}\n{a}", header(c, Set::Development, &identity));
        let h = format!("{}\n", header(c, Set::HeldOut, &identity));
        let error = parse_both(c, &d, &h).unwrap_err();
        println!("{}", serde_json::json!(["rows", d, h, error]));
    }
}

pub fn lc_boundary_rows() {
    let c = crate::ranges::LEGACY;
    let [dev, held] = Set::BOTH.map(|set| fs::read_to_string(path(c, set)).unwrap());
    parse_both(c, &dev, &held).unwrap();
    let line = dev.lines().nth(1).unwrap();
    println!(
        "{}",
        serde_json::json!(["commit", line, held.lines().nth(1).unwrap()])
    );
    let a = format!("-{line}");
    let key = generation(&a, "");
    let d = format!("{}\n{a}", header(c, Set::Development, &key));
    let h = format!("{}\n", header(c, Set::HeldOut, &key));
    println!(
        "{}",
        serde_json::json!(["rows", d, h, parse_both(c, &d, &h).unwrap_err()])
    );
}
