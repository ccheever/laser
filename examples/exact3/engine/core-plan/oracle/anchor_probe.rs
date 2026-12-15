// Exercise the Rust error-return boundary against the stock probe's
// observed anchor words. The index keeps both keys on either error.
extern crate alloc;
include!("adapter/index.rs");

fn main() {
    let mut index = SizeIndex::new(f64::MAX).unwrap();
    index.replace_keys(vec![Rc::from("one")], None).unwrap();
    let token = index.measurement_token_at(0).unwrap();
    assert!(index.set_measured_height_at(0, token, 1.).unwrap());
    index
        .splice_keys(1, 1, vec![(Rc::from("two"), None)])
        .unwrap();
    let original = index.capture_anchor(0.5, 1., false).unwrap();
    let mut cases = 0;
    for line in include_str!("vectors.tsv").lines() {
        if !line.starts_with("trace\trefused_splice\t4\t") {
            continue;
        }
        let row: Vec<_> = line.split('\t').collect();
        if row[6] == "0" {
            continue;
        }
        let mut anchor = original.clone();
        let data: Vec<u8> = row[3]
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        let mut start = 0;
        let keys = row[4]
            .split(',')
            .map(|s| {
                let end = s.parse().unwrap();
                let key = Rc::from(core::str::from_utf8(&data[start..end]).unwrap());
                start = end;
                key
            })
            .collect();
        let before = work::entries();
        let err = index.replace_keys(keys, Some(&mut anchor)).unwrap_err();
        let mut observed = anchor.0[..6].to_vec();
        observed.push(work::entries() - before);
        let expected: Vec<u64> = row[7].split(',').map(|v| v.parse().unwrap()).collect();
        assert_eq!(observed, expected);
        match (row[6], err) {
            ("5", IndexError::ExtentOverflow) => (),
            ("3", IndexError::DuplicateKey(key)) => assert_eq!(key, "two"),
            pair => panic!("{pair:?}"),
        }
        assert_eq!(index.key(0), Some("one"));
        assert_eq!(index.key(1), Some("two"));
        cases += 1;
    }
    assert!(cases > 0);
    println!("{cases} refused replacements matched");
    println!("{} interleaved previews matched", replay_previews());
    let membership = ["indexed", "indexed_overflow", "refused_ends"].map(replay_membership);
    assert!(membership.iter().all(|n| *n != 0));
    println!(
        "{} membership operations matched",
        membership.iter().sum::<usize>()
    );
}

fn numbers(text: &str) -> Vec<u64> {
    text.split(',')
        .filter(|v| !v.is_empty() && *v != "-")
        .map(|v| v.parse().unwrap())
        .collect()
}

fn keys(bytes: &[u8], ends: &[u64], stride: usize) -> Vec<Rc<str>> {
    let mut start = 0;
    ends.iter()
        .step_by(stride)
        .map(|&v| {
            let end = v as usize;
            let key = Rc::from(core::str::from_utf8(&bytes[start..end]).unwrap());
            start = end;
            key
        })
        .collect()
}

// Use the public wrapper for edits and key views. The full K replay
// additionally checks the private tree and per-query traversal costs.
fn replay_membership(trace: &str) -> usize {
    let prefix = format!("trace\t{trace}\t");
    let mut lines = include_str!("vectors.tsv")
        .lines()
        .filter(|line| line.starts_with(&prefix));
    let launch = lines.next().unwrap();
    let mut index = SizeIndex::new(f64::from_bits(
        numbers(launch.split('\t').nth(5).unwrap())[0],
    ))
    .unwrap();
    let mut cases = 0;
    for line in lines {
        let row: Vec<_> = line.split('\t').collect();
        let data: Vec<u8> = row[3]
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        let ends = numbers(row[4]);
        let args = numbers(row[5]);
        let expected = numbers(row[7]);
        let before = work::entries();
        let result = match row[2] {
            "1" => Ok(index.arm()),
            "3" => Ok(index.rollback()),
            "4" => index.replace_keys(keys(&data, &ends, 1), None),
            "5" => index.push_back(Rc::from(core::str::from_utf8(&data).unwrap())),
            "6" => index.push_front(Rc::from(core::str::from_utf8(&data).unwrap())),
            "7" => index.pop_back().map(|b| assert_eq!(b as u64, expected[0])),
            "8" => index.pop_front().map(|b| assert_eq!(b as u64, expected[0])),
            "9" => {
                let moves = keys(&data, &ends, 2)
                    .into_iter()
                    .zip(ends.chunks_exact(2).map(|pair| position(pair[1])))
                    .collect();
                index.splice_keys(args[0] as usize, args[1] as usize, moves)
            }
            "10" => Ok(assert_eq!(index.len() as u64, expected[0])),
            "20" => index
                .set_measured_height_at(
                    args[0] as usize,
                    MeasurementToken {
                        epoch: args[1],
                        generation: args[2],
                    },
                    f64::from_bits(args[3]),
                )
                .map(|b| assert_eq!(b as u64, expected[0])),
            "26" => index.resize(
                f64::from_bits(args[0]),
                f64::from_bits(args[1]),
                &ends.iter().map(|&p| p as usize).collect::<Vec<_>>(),
            ),
            "36" => {
                let order = keys(&data, &ends, 1);
                assert_eq!(order.len(), index.len());
                for (i, key) in order.iter().enumerate() {
                    assert_eq!(index.key(i), Some(key.as_ref()));
                }
                Ok(())
            }
            "42" => {
                let mut order = vec![Rc::from(""); ends.len() / 2];
                let mut map = std::collections::HashMap::new();
                for (key, pair) in keys(&data, &ends, 2).into_iter().zip(ends.chunks_exact(2)) {
                    order[pair[1] as usize] = key.clone();
                    map.insert(key, pair[1] as usize);
                }
                index.replace_keys_indexed(order, map)
            }
            "11" | "12" | "13" | "14" | "35" => continue,
            op => panic!("missing wrapper for {op}"),
        };
        match (row[6], result) {
            ("0", Ok(()))
            | ("1", Err(IndexError::InvalidHeight))
            | ("5", Err(IndexError::ExtentOverflow)) => (),
            ("3", Err(IndexError::DuplicateKey(key))) => assert_eq!(key, "tail"),
            pair => panic!("{pair:?} on {line}"),
        }
        if matches!(row[2], "4" | "9" | "26" | "42") {
            assert_eq!(
                work::entries() - before,
                *expected.last().unwrap(),
                "{line}"
            );
        }
        cases += 1;
    }
    cases
}

fn replay_previews() -> usize {
    let mut lines = include_str!("vectors.tsv")
        .lines()
        .filter(|line| line.starts_with("trace\tparallel_previews\t"))
        .map(|line| line.split('\t').collect::<Vec<_>>());
    let launch = lines.next().unwrap();
    let mut index = SizeIndex::new(f64::from_bits(numbers(launch[5])[0])).unwrap();
    let replace = lines.next().unwrap();
    let data: Vec<u8> = replace[3]
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect();
    index
        .replace_keys(keys(&data, &numbers(replace[4]), 1), None)
        .unwrap();
    let mut views = [index.preview_heights(), index.preview_heights()];
    let mut cases = 0;
    for row in lines {
        let args = numbers(row[5]);
        let id = row[2].parse::<usize>().unwrap() - 38;
        let before = work::entries();
        views[id].set_height(args[0] as usize, f64::from_bits(args[1]));
        let observed = [
            views[0].total_height().to_bits(),
            views[1].total_height().to_bits(),
            index.total_height().to_bits(),
            work::entries() - before,
        ];
        assert_eq!(observed.as_slice(), numbers(row[7]));
        cases += 1;
    }
    drop(views);
    assert!(cases > 0);
    // New previews must see the unchanged tree even after slot reuse.
    let mut again = index.preview_heights();
    assert_eq!(again.total_height(), index.total_height());
    again.set_height(0, 0.);
    drop(again);
    index.push_back(Rc::from("new")).unwrap();
    assert!(index.pop_back().unwrap());
    cases
}
