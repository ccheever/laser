fn record_percent() {
    for p in [0, 1, 29, 100, 65535] {
        for binary in [false, true] {
            let write = if binary {
                binary_fraction_percentage
            } else {
                written_percentage
            };
            let style = write(p);
            let f = length_words(style.size[0]);
            let debug = format!("{:?}", style.size[0]);
            let read = engine(&style, &TextStyle::default())[8].clone();
            for browser in [format!("{p}%"), read.clone(), "wrong".to_owned()] {
                let failures = percentage_failures(write, &[(p, browser.clone())]);
                println!(
                    "{}",
                    serde_json::json!(["percent", p, binary, f, debug, read, browser, failures])
                );
            }
        }
    }
}
