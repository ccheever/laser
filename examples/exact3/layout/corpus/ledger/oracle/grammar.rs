fn grammar(n: usize) -> [[usize; 2]; 2] {
    use std::collections::BTreeMap;
    let rows = BTreeMap::from([(
        "width:4px".to_owned(),
        property::Property::Width(property::Size::Px(4)),
    )]);
    let mut counts = [[0; 2]; 2];
    let mut random = 0xfa6a2bcc0b306238u64;
    let mut draw = || {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        random as usize
    };
    for i in 0..n {
        let start = draw();
        let style = [
            "",
            " style=\"width:4px\"",
            " style=\"width:4px;width:4px\"",
            " style=\"no\"",
        ][draw() % 4];
        let word = [
            "",
            "a",
            "&amp;lt;",
            "&#10;&#9;",
            "&lt;é&gt;",
            "\0",
            "\r\n",
            "&amp;",
        ][draw() % 8];
        let leaf = match draw() % 4 {
            0 => "<span data-box=\"1\">a</span>",
            1 => "<div data-box=\"1\"><span data-box=\"2\"></span></div>",
            2 => "<img data-box=\"1\" data-natural=\"1x0\" src=\"\">",
            _ => "",
        };
        let mut html = format!("<div data-box=\"0\"{style}>{word}{leaf}</div>");
        if i % 2 == 0 {
            let at = start % html.len();
            if html.is_char_boundary(at) {
                if i % 6 == 0 {
                    html.truncate(at)
                } else {
                    html.insert(at, char::from(i as u8))
                }
            }
        }
        let answer = representatives::spelling(&html);
        counts[0][usize::from(answer.is_ok())] += 1;
        assert_eq!(adapter::parse(&html, &rows), answer, "{i} {html:?}");
        let wrong = draw() % 5 == 0;
        let seed = draw() as u64;
        let key = if wrong { seed.wrapping_add(1) } else { seed };
        let suffix = ["differs", "differs\t", "matched", "differs\r", "differs\tx"][draw() % 5];
        let ledger = format!("{seed}\tx\t{suffix}\n{seed}\tz\t{suffix}\n");
        let body = match draw() % 7 {
            0 => format!("header\n1\tx\t{key}\t-\t"),
            1 => format!("header\n1\tx\t{key}"),
            2 => format!("header\n{}\tx\t{key}\t-\t?\r\n", word),
            3 => format!("header\n2\tx\t{word}\t-\t?\n"),
            _ => format!("header\n1\tx\t{key}\t-\t?\n"),
        };
        let answer = reduce::cluster_rows(&ledger, &body)
            .err()
            .unwrap_or_default();
        counts[1][usize::from(answer.is_empty())] += 1;
        let mut dst = [0; 512];
        let m =
            lc::lc_reduce_cluster_rows(ledger.as_bytes(), body.as_bytes(), &mut [0; 16], &mut dst)
                .unwrap();
        assert_eq!(
            &dst[..usize::try_from(m).unwrap()],
            answer.as_bytes(),
            "{i} {ledger:?} {body:?}"
        );
    }
    counts
}
