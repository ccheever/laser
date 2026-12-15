fn main() {
    for s in [
        "",
        "on",
        "off",
        "OFF",
        "   off\n",
        "off webauthn",
        "webauthn",
        "section-a billing work Email webauthn",
        "section- tel",
        "section-1 home tel",
        "section-foo work name",
        "shipping email",
        "home tel-local",
        "mobile impp",
        "a b c d e f",
        "wrong",
        "email name",
        "section-A billing home tel webauthn",
        "section- shipping email",
        "cc-number",
        "address-line1",
        "name",
        "tel",
        "email",
        "url",
        "WORK EMAIL",
        "\u{b}off",
        "\roff\t",
    ] {
        let expected = match autocomplete(s) {
            Ok((value, off)) => value.unwrap_or(255) | ((off as u32) << 8),
            Err(e) if e.starts_with("autocomplete") => 513,
            Err(_) => 514,
        };
        println!(
            "autocomplete\t{}\t{expected}",
            s.bytes().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    let mut keys = CommandTargets::default();
    for (s, n) in [
        ("", 5),
        ("x", 8),
        ("y", u32::MAX),
        ("x", 3),
        ("x", 9),
        ("é", 1),
    ] {
        keys.record(s.to_owned(), n);
        let got = keys.resolve(s).map_or(0, |i| 0x100000000 | u64::from(i));
        println!(
            "target\t{}\t{n}\t{got}",
            s.bytes().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
}
