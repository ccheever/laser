pub fn lc_pairs() -> [usize; 4] {
    let mut counts = [0usize; 4];
    let mut random = 197618995u64;
    let mut next = || {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        random as usize
    };
    let fragments = [
        "",
        "\r",
        "\n",
        "\r\n",
        "\n\n",
        "\t",
        "-",
        "0,0,1,2,3,4",
        "\0",
        "א",
        "\u{10ffff}",
        "😀",
        ";t=",
        "1,2",
        "a",
        "0000",
    ];
    for i in 0..1_000_000usize {
        let c = CORPORA[next() % CORPORA.len()];
        let a = (0..next() % 6)
            .map(|_| fragments[next() % 16])
            .collect::<String>();
        let b = (0..next() % 6)
            .map(|_| fragments[next() % 16])
            .collect::<String>();
        let identity = generation(&a, &b);
        let mut dev = format!("{}\n{a}", header(c, Set::Development, &identity));
        let mut held = format!("{}\n{b}", header(c, Set::HeldOut, &identity));
        match i % 9 {
            0 => dev.clear(),
            1 => held.clear(),
            2 => dev.insert(0, '\r'),
            3 => held.insert(0, '\t'),
            4 => dev.push(' '),
            5 => held.push('\n'),
            6 => {
                held = dev.clone();
            }
            _ => (),
        }
        let actual = crate::adapter::pair(c, &dev, &held);
        match actual {
            Ok((x, y)) => {
                assert_eq!((x, y), (a.as_str(), b.as_str()), "{i} {dev:?} {held:?}");
                assert!(i % 9 >= 7);
                counts[0] += 1;
            }
            Err(e) => {
                let err = parse_both(c, &dev, &held).unwrap_err();
                assert_eq!(e, err, "{i} {dev:?} {held:?}");
                counts[if e.contains("development") {
                    1
                } else if e.contains("held-out") {
                    2
                } else {
                    3
                }] += 1;
            }
        }
    }
    counts
}
