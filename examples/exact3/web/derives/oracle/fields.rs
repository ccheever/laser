fn field_cases() {
    let words = [
        "", "cc-", "cC-x", "cc", "Xcc-a", "one-TIME-code", "current-password",
        "new-password", "password", "Off", "transaction-currency", "TRANSACTION-amount",
        "username webauthn", "one-time-code\u{b}x", "x\tcc-\r", " x\x0coff\n", "PaSSword",
        "z\u{a0}OFF", "é PASSWORD", "new-passwordx", "password ", "cc-\0",
    ];
    for word in words {
        for sensitive in [false, true] {
            let a = autofill(word, sensitive);
            println!("field\t1\t{}\t{}\t{:02x}", sensitive as u8, hex(word), a as u8);
        }
        println!("field\t0\t1\t{}\t{:02x}", hex(word), word.eq_ignore_ascii_case("password") as u8);
    }
    let mut seed = 0x1ce5_731bu32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let mut input = String::new();
    for _ in 0..1_000_000 {
        input.clear();
        for _ in 0..next()%5 {
            input.push_str(words[next()%words.len()]);
            input.push([' ', '\u{b}', '\n', '\t', '\r', '\u{c}', '.', '\0'][next()%8]);
        }
        let sense = next() & 1 != 0;
        let auto = next() & 1 != 0;
        let expected = if auto { autofill(&input, sense) } else { input.eq_ignore_ascii_case("password") };
        assert_eq!(web_derives_field(input.as_bytes(), auto as u8, sense as u8).unwrap(),
                   expected as i32, "{input:?}");
    }
}
