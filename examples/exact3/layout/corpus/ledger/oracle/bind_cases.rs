pub fn cluster_vectors() {
    use serde_json::json;
    let ledger =
        "1\tx\tdiffers\n1\ty\tdiffers\r\n9\tq\tmatched\n+2\tq\tdiffers\td\nabc\tf\tdiffers\n";
    for body in [
        "",
        "head\n1",
        "head\n1\ta\tb\tc",
        "head\nna\ta\tb\tc\td",
        "head\n1\ta\tno\tc\td",
        "head\n1\ta\t9\tc\td",
        "head\n1\ta\t2\tc\t",
        "head\n1\ta\t2\tc\td",
        "head\n1\ta\t2\tc\td\r\n1\ta\t1\tc\td\textra",
        "head\n+2\ta\t+1\tc\tunattributed\n",
    ] {
        let c = crate::ranges::LEGACY;
        let bind = binding(c, ledger).unwrap();
        let file = format!(
            "# layout corpus clusters; {bind}; body {}\n{body}",
            hex(body)
        );
        let result = verify_clusters(c, &file, ledger);
        assert_eq!(cluster_rows(ledger, body), result);
        println!(
            "{}",
            json!([
                "cluster",
                ledger,
                file,
                bind,
                result.err().unwrap_or_default()
            ])
        );
    }
    let c = crate::ranges::LEGACY;
    for file in ["no header", "edited\nrows"] {
        println!(
            "{}",
            json!([
                "cluster",
                ledger,
                file,
                binding(c, ledger).unwrap(),
                verify_clusters(c, file, ledger).unwrap_err()
            ])
        );
    }
    let generation = "abcd";
    let key = format!(
        "ledger {}; reducer {}; rules {}; generation {generation}",
        hex("a"),
        hex("b"),
        hex("c")
    );
    println!("{}", json!(["binding", key]));
}
