mod k {
    include!(concat!(env!("LC_LIB"), "/inline.rs"));
}
fn main() {
    use std::collections::BTreeSet;
    let mut seed = 0x1186_0004u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut counts = [[0usize; 2]; 3];
    for i in 0..1_000_000 {
        let mut data = String::new();
        for _ in 0..next() % 6 {
            data.push_str(
                [
                    "a\td\tf", "a\td", "a\t", "", "\t", "a", "a\td\t\t", "b\td", "a\td\r", "雪",
                    "a\te", "a\td\t\r",
                ][next() as usize % 12],
            );
            data.push_str(["", "\r", "\n", "\r\n"][next() as usize % 4]);
        }
        if i % 32 == 0 {
            data.push(char::from(i as u8));
        }
        if i % 4096 == 0 {
            data.push_str(&"\t".repeat(4096));
        }
        let n = k::lc_inline_rows(data.as_bytes()).unwrap() as usize;
        assert_eq!(n, data.lines().count(), "{i} {data:?}");
        counts[0][(n > 0) as usize] += 1;
        let mut at = [0u32; 3];
        let got = k::lc_controls_inline_compare_with_digest(data.as_bytes(), b"a", b"d", &mut at)
            .unwrap();
        let expected = match data.lines().next() {
            None => 1,
            Some(line) => {
                let mut fields = line.split('\t');
                if fields.next() != Some("a") {
                    2
                } else if fields.next() != Some("d") {
                    3
                } else {
                    let rest = fields.collect::<Vec<_>>().join("\t");
                    assert_eq!(&data[at[1] as usize..at[2] as usize], rest, "{i} {data:?}");
                    assert_eq!(
                        at[0] as usize,
                        data.find('\n').map_or(data.len(), |x| x + 1),
                        "{i} {data:?}"
                    );
                    0
                }
            }
        };
        assert_eq!(got, expected, "{i} {data:?}");
        counts[1][(got == 0) as usize] += 1;
        let old = ["", "a\td\tf\n", "a\td\r\n\n", &data, "a\nb\nc\na\n"][next() as usize % 5];
        let mut report = [0u32; 82];
        let changed =
            k::lc_controls_inline_matches_kept(old.as_bytes(), data.as_bytes(), false, &mut report)
                .unwrap();
        assert_eq!(changed, (old != data) as u32, "{i} {old:?} {data:?}");
        counts[2][(changed == 0) as usize] += 1;
        if changed != 0 {
            for (a, b, pos) in [(data.as_str(), old, 0), (old, data.as_str(), 41)] {
                let x: BTreeSet<_> = a.lines().collect();
                let y: BTreeSet<_> = b.lines().collect();
                let rows: Vec<_> = x.difference(&y).collect();
                assert_eq!(rows.len(), report[pos] as usize, "{i} {old:?} {data:?}");
                for (j, row) in rows.into_iter().take(20).enumerate() {
                    let start = report[pos + 1 + 2 * j] as usize;
                    let end = report[pos + 2 + 2 * j] as usize;
                    assert_eq!(&a[start..end], *row, "{i} {old:?} {data:?}");
                }
            }
        }
    }
    println!(
        "{}",
        serde_json::json!({"nonempty":counts[0],"matched":counts[1],"equal":counts[2]})
    );
}
