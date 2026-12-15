pub fn matched(corpus: Corpus, set: Set, s: &str) -> Result<BTreeSet<u64>, String> {
    matched_seeds(corpus, set, s)
}
pub fn reads() {
    use serde_json::json;
    for (set, header, rows) in [
        (
            Set::Development,
            OUTCOMES,
            &[
                "",
                "6000\tx\tmatched",
                "6500\tx\tmatched",
                "6499\tx\tmatched\tdetail\r\n6000\ty\tmatched",
                "6001\tx\tmatched\n6001\tx\tmatched",
                "雪\tx\tmatched",
                "6000\tx\tmatched!",
            ][..],
        ),
        (
            Set::HeldOut,
            MATCHED_SEEDS,
            &[
                "",
                "6500\t6500",
                "6500\t6501\n6501\t6502",
                "6500\t6501\n6502\t6504",
                "6500",
                "6500\t6501\t6502",
                "6499\t6499",
                "6999\t7000",
                "6501\t6500",
            ][..],
        ),
    ] {
        for row in rows {
            let text = format!("prefix\n{header}{row}");
            let (status, offsets) = match matched(CORPORA[1], set, &text) {
                Ok(x) => (
                    0,
                    x.into_iter().map(|v| (v % 500) as i32).collect::<Vec<_>>(),
                ),
                Err(e) if e.contains("invalid floor seed") => (3, vec![]),
                Err(e) if e.contains("invalid held-out seed run") => (2, vec![]),
                Err(e) if e.contains("disordered") => (4, vec![]),
                Err(e) => panic!("{e}"),
            };
            println!("{}", json!(["matched", set as u32, text, status, offsets]));
        }
    }
}
pub fn observed(a: &str, b: &str) -> Option<String> {
    ledger_difference(a, b)
}
pub fn runs(a: &BTreeSet<u64>) -> String {
    let mut s = String::new();
    write_seed_runs(&mut s, a);
    s
}
pub fn floor(s: Set, a: &BTreeSet<u64>, b: &BTreeSet<u64>, r: bool) -> String {
    check_floor(s, a, b, r).err().unwrap_or_default()
}
pub fn record() {
    use serde_json::json;
    for a in [
        "",
        "\n",
        "\r",
        "0\ta\n",
        "0\ta",
        "1\r\n",
        "1\n",
        "1\n\n",
        "Δ\t\r\n0\n",
    ] {
        for b in ["", "\n", "0\ta\n", "1\n", "1\r\n", "x\n\ny"] {
            println!(
                "{}",
                json!(["diff", a, b, observed(a, b).unwrap_or_default()])
            );
        }
    }
    for a in [
        vec![],
        vec![0, 1, 2, 4, 7, 8],
        vec![3, 4, 5, 7, 9, 10, 11],
        vec![3000, 3002, 3003, 5999],
    ] {
        let a: BTreeSet<_> = a.into_iter().collect();
        println!("{}", json!(["runs", a, runs(&a)]));
        for s in Set::BOTH {
            for refresh in [false, true] {
                let b = BTreeSet::from([1, 2, 4, 7, 10]);
                println!(
                    "{}",
                    json!(["floor", a, b, s as u32, refresh, floor(s, &a, &b, refresh)])
                );
            }
        }
    }
}
