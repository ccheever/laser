    let patterns=Patterns::load(None).unwrap();
    for line in [
        "", " ", " \t", "\u{2003}", "Co-Authored-By: Fixture <user@example.org>",
        "co-authored-by: Fixture <a@b> extra", "Co-Authored-By: <a@b>",
        "Co-AUTHORED-By: Fixture <a@@b>", "Signed-off-by: abc", "A: ", "X:\tfoo",
        "Copyright", "/* Copyright X", "   /*** (C) 1234", " * Licensed under X",
        "Copyrighted", "## Copyright", "Licensed\tunder", "# (c) T", "   <!-- SPDX-License-Identifier: M",
        "unit.internal", "unit.lan", "a.b.corp", "A-a.LOCAL", "My.TS.NET!", "a.-b.local", "a-.local",
        "unit.internal.example", "unit.internal-", "unit.localβ", ".env.local", "_name.lan",
        "10.0.0.1", "10.255.254.255", "172.16.0.0", "172.31.255.255", "192.168.1.1",
        "172.15.0.0", "172.32.0.0", "192.169.1.1", "10.00.0.1", "10.0.0.256", "110.0.0.1", "10.0.0.10.",
        "K.local", "x.tſ.net", "https://a.internal/path", "éa.lan", "http://192.168.1.1"
    ] {
        let flags=u32::from(patterns.set.matches(line).matched(0))
            +2*u32::from(patterns.legal.is_match(line))
            +4*u32::from(patterns.trailer.is_match(line))
            +8*u32::from(line.trim().is_empty());
        let end=patterns.author.find(line).map_or(0,|m|m.end());
        rows.push(serde_json::json!(["privacy",line,flags,end]));
    }
