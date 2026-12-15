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
