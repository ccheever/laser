// Exercise the Rust error-return boundary against the stock probe's
// observed anchor words. The index keeps both keys on either error.
extern crate alloc;
include!("adapter/index.rs");

include!("observer.rs");

fn main() {
    let expected: Vec<_> = include_str!("vectors.tsv").lines()
        .filter(|s| s.starts_with("trace\tobserver\t52\t"))
        .map(|s| {
            let row: Vec<_> = s.split('\t').collect();
            (row[5].parse::<u64>().unwrap(), row[7].parse::<u64>().unwrap())
        })
        .collect();
    assert!(!expected.is_empty());
    assert_eq!(observe_indices(), expected);
    let before = work::entries();
    let other = std::thread::spawn(|| {
        assert_eq!(work::entries(), 0);
        observe_indices()
    });
    assert_eq!(other.join().unwrap(), expected);
    assert_eq!(work::entries(), before);
    println!("{} observer samples matched", expected.len() * 2);
    println!("{} error displays matched", replay_errors());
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
        let data = unhex(row[3]);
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
    let methods = [
        "measure",
        "preview",
        "spread_work",
        "spread_overflow",
        "accessors",
        "anchor_work",
        "window_pins",
    ]
    .map(replay_membership);
    assert!(methods.iter().all(|n| *n != 0));
    println!(
        "{} measurement and geometry operations matched",
        methods.iter().sum::<usize>()
    );
    let scanned = replay_membership("fingerprints");
    let snapshots = include_str!("vectors.tsv").lines()
        .filter(|s| s.starts_with("trace\tfingerprints\t53\t")).count();
    assert!(scanned >= snapshots && snapshots > 0);
    println!("{snapshots} fingerprints matched");
    let membership = [
        "indexed",
        "indexed_overflow",
        "refused_ends",
        "refused_growth",
    ]
    .map(replay_membership);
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
    let mut segments = vec![];
    for line in lines {
        let row: Vec<_> = line.split('\t').collect();
        let data = unhex(row[3]);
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
                assert_eq!(index.order().as_ref(), order);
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
            "11" => Ok(assert_eq!(
                index.position(core::str::from_utf8(&data).unwrap()),
                position(expected[0])
            )),
            "12" => {
                let i = args[0] as usize;
                assert_eq!(index.height(i).map(f64::to_bits), expected.get(1).copied());
                if expected[0] == 1 {
                    assert_eq!(
                        index.measurement_token_at(i),
                        Some(MeasurementToken {
                            epoch: expected[2],
                            generation: expected[3]
                        })
                    );
                    assert_eq!(index.is_measured_at(i), expected[2] == expected[4]);
                    assert_eq!(index.shared_key(i).unwrap().len() as u64, expected[5]);
                }
                Ok(())
            }
            "13" => {
                let prefix = index.prefix(args[0] as usize);
                assert_eq!(prefix.is_some() as u64, expected[0]);
                if let Some(size) = prefix {
                    assert_eq!(size.to_bits(), expected[1]);
                }
                Ok(())
            }
            "14" => Ok(assert_eq!(
                [
                    index.total_height(),
                    index.leading(),
                    index.trailing(),
                    index.scroll_extent(),
                    index.item_gap()
                ]
                .map(f64::to_bits),
                expected[..5]
            )),
            "15" => Ok(assert_eq!(
                index.range_measured(args[0] as usize..args[1] as usize) as u64,
                expected[0]
            )),
            "16" => index
                .row_at(f64::from_bits(args[0]))
                .map(|i| assert_eq!(i, position(expected[0]))),
            "17" => Ok(assert_eq!(
                index.max_offset(f64::from_bits(args[0])).to_bits(),
                expected[0]
            )),
            "30" => index
                .capture_anchor(
                    f64::from_bits(args[0]),
                    f64::from_bits(args[1]),
                    args[2] != 0,
                )
                .map(|anchor| assert_eq!(anchor.0[..6], expected[..6])),
            "31" | "32" => {
                let mut anchor = Anchor([0; 10]);
                anchor.0[..6].copy_from_slice(&args[..6]);
                let mut calls = 0;
                let resolve = |old: usize| {
                    assert_eq!(old as u64, args[0]);
                    calls += 1;
                    position(*args.last().unwrap())
                };
                let result = if row[2] == "31" {
                    index.retarget_anchor(&mut anchor, resolve);
                    assert_eq!(anchor.0[..6], expected[..6]);
                    Ok(())
                } else {
                    index
                        .restore_anchor(&anchor, f64::from_bits(args[6]), resolve)
                        .map(|(offset, shift)| {
                            assert_eq!([offset.to_bits(), shift.to_bits()], expected[..2])
                        })
                };
                assert_eq!(calls, expected[expected.len() - 2], "{line}");
                result
            }
            "18" => {
                let i = args[0] as usize;
                let size = f64::from_bits(args[1]);
                assert_eq!(index.noise_at(i, size) as u64, expected[0]);
                assert_eq!(index.denoised(i, size).to_bits(), expected[1]);
                Ok(())
            }
            "19" => Ok(assert_eq!(
                index.padded_extent_definitely_fits(f64::from_bits(args[0])) as u64,
                expected[0]
            )),
            "21" => index.invalidate_all(),
            "22" => index
                .invalidate_row(core::str::from_utf8(&data).unwrap())
                .map(|tok| assert_eq!([tok.epoch, tok.generation], expected[..2])),
            "23" => Ok(index.set_leading(f64::from_bits(args[0]))),
            "24" => Ok(index.set_trailing(f64::from_bits(args[0]))),
            "25" => {
                index.spread_estimates(args[0] as usize..args[1] as usize, f64::from_bits(args[2]))
            }
            "27" => {
                let mut preview = index.preview_heights();
                for (&p, bytes) in ends.iter().zip(data.chunks_exact(8)) {
                    preview.set_height(p as usize, f64::from_le_bytes(bytes.try_into().unwrap()));
                }
                assert_eq!(preview.total_height().to_bits(), expected[0]);
                Ok(())
            }
            "28" => {
                let key = core::str::from_utf8(&data).unwrap();
                let tok = index.measurement_token(key);
                assert_eq!(tok.is_some() as u64, expected[0]);
                if let Some(t) = tok {
                    assert_eq!(
                        [t.epoch, t.generation, index.is_measured(key) as u64],
                        expected[1..4]
                    );
                }
                Ok(())
            }
            "29" => index
                .set_measured_height(
                    core::str::from_utf8(&data).unwrap(),
                    MeasurementToken {
                        epoch: args[1],
                        generation: args[2],
                    },
                    f64::from_bits(args[3]),
                )
                .map(|ok| assert_eq!(ok as u64, expected[0])),
            "51" => {
                let (a, b) = data.split_at(ends[0] as usize);
                let pins = [
                    (args[4] != 0).then(|| core::str::from_utf8(a).unwrap()),
                    (args[5] != 0).then(|| core::str::from_utf8(b).unwrap()),
                ];
                let [raw, port, left, right] =
                    [args[0], args[1], args[2], args[3]].map(f64::from_bits);
                index.window_led(raw, port, [left, right], pins).map(|w| {
                    assert_eq!(w.offset.to_bits(), expected[0]);
                    assert_eq!(w.visible, range(expected[1]));
                    assert_eq!(w.overscan, range(expected[2]));
                    assert_eq!(w.segments.len() as u64, expected[3]);
                    segments = w.segments;
                })
            }
            "33" => {
                let pins = [args[4], args[5]].map(|at| position(at).and_then(|i| index.key(i)));
                assert_eq!([args[2], args[3]], [args[1]; 2]);
                let window = index
                    .window(f64::from_bits(args[0]), f64::from_bits(args[1]), pins)
                    .unwrap();
                assert_eq!(window.offset.to_bits(), expected[0]);
                assert_eq!(window.visible, range(expected[1]));
                assert_eq!(window.overscan, range(expected[2]));
                assert_eq!(window.segments.len() as u64, expected[3]);
                segments = window.segments;
                Ok(())
            }
            "34" => Ok(assert_eq!(segments[args[0] as usize], range(expected[0]))),
            "35" | "50" => continue,
            "53" => Ok(assert_eq!(index.fingerprint().as_bytes(), data.as_slice())),
            "47" => Ok(assert_eq!(
                [index.leading(), index.trailing(), index.item_gap()].map(f64::to_bits),
                expected[..3]
            )),
            "48" => Ok(assert_eq!(
                index.shared_key(args[0] as usize).is_some() as u64,
                expected[0]
            )),
            "49" => Ok(assert_eq!(
                index
                    .denoised(args[0] as usize, f64::from_bits(args[1]))
                    .to_bits(),
                expected[1]
            )),

            op => panic!("missing wrapper for {op}"),
        };
        match (row[6], result) {
            ("0", Ok(()))
            | ("1", Err(IndexError::InvalidHeight))
            | ("2", Err(IndexError::InvalidGeometry))
            | ("5", Err(IndexError::ExtentOverflow)) => (),
            ("4", Err(IndexError::UnknownKey(key))) => assert_eq!(key, "lost"),
            ("3", Err(IndexError::DuplicateKey(key))) => assert_eq!(key, "tail"),
            pair => panic!("{pair:?} on {line}"),
        }
        if matches!(
            row[2],
            "3" | "4"
                | "5"
                | "6"
                | "7"
                | "8"
                | "9"
                | "11"
                | "13"
                | "15"
                | "16"
                | "17"
                | "30"
                | "31"
                | "32"
                | "20"
                | "22"
                | "25"
                | "26"
                | "27"
                | "29"
                | "42"
                | "47"
                | "48"
                | "49"
                | "51"
                | "53"
        ) {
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
    let data = unhex(replace[3]);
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

fn unhex(data: &str) -> Vec<u8> {
    assert_eq!(data.len() % 2, 0);
    data.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn replay_errors() -> usize {
    use IndexError::*;
    let mut codes = [false; 7];
    let mut cases = 0;
    for line in include_str!("vectors.tsv")
        .lines()
        .filter(|l| l.starts_with("trace\terrors\t37\t"))
    {
        let row: Vec<_> = line.split('\t').collect();
        let data = unhex(row[3]);
        let (key, text) = data.split_at(row[4].parse().unwrap());
        let key = core::str::from_utf8(key).unwrap();
        let code = row[5].parse::<usize>().unwrap();
        let error = match code {
            1 => InvalidHeight,
            2 => InvalidGeometry,
            3 => DuplicateKey(key.into()),
            4 => UnknownKey(key.into()),
            5 => ExtentOverflow,
            6 => CapacityOverflow,
            7 => GenerationExhausted,
            _ => panic!("unexpected error code {code}"),
        };
        let object: &dyn core::error::Error = &error;
        assert_eq!(object.to_string().as_bytes(), text);
        let mut short = vec![0xa5; text.len() - 1];
        assert_eq!(
            native::ffi::cp_index_format_error(code as u32, key.as_bytes(), &mut short).unwrap(),
            text.len() as u64
        );
        assert!(short.iter().all(|byte| *byte == 0xa5));
        codes[code - 1] = true;
        cases += 1;
    }
    assert!(codes.into_iter().all(|seen| seen));
    cases
}
