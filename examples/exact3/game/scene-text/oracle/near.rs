use crate::{
    near::{nearest, some_of, Near},
    Seed, Seeds,
};
fn field(data: &mut Vec<u8>, s: &str) {
    data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    data.extend(s.as_bytes());
}

pub fn record() {
    for flag in [0, 1, 2, 4] {
        for bytes in [
            0,
            1,
            1234,
            (u64::MAX - 65536) / 64,
            (u64::MAX - 65536) / 64 + 1,
            u64::MAX,
        ] {
            let seeds = Seeds(match flag {
                1 => Some(Seed::NearPastTwo),
                2 => Some(Seed::NearUnbounded),
                4 => Some(Seed::RowsUnbounded),
                _ => None,
            });
            let near = Near::new(bytes, seeds);
            let mut data = vec![flag];
            data.extend(bytes.to_le_bytes());
            data.extend(near.balance().to_le_bytes());
            near.probe(113);
            data.extend(near.probes().to_le_bytes());
            for size in [1, 268435455, 1, 9] {
                data.extend(u64::to_le_bytes(size));
                data.push(near.hold(size) as u8);
            }
            data.extend(near.release(1).to_le_bytes());
            let long = "x".repeat(256);
            let exact = "x".repeat(254);
            for (word, list) in [
                ("a", vec![]),
                ("a", vec!["abcd"]),
                ("a", vec!["abc"]),
                ("b", vec!["c", "a", "b", "b"]),
                ("b", vec!["c", "a", "z"]),
                ("x", vec![""]),
                ("", vec!["x"]),
                ("", vec![""]),
                ("xø🙂", vec!["xæ🙂", "bø🙂"]),
                ("near", vec!["bear", "far", "ear", "Year", "year"]),
                (
                    "abcdef",
                    vec!["abc", "abcdefghi", "ab", "abcde", "abcd", "abcdefgh"],
                ),
                (&long, vec![&exact]),
                (&long, vec![&long]),
                ("x", vec!["x", "y"]),
            ] {
                let answer = nearest(word, list.iter().copied(), &near);
                field(&mut data, word);
                data.extend(u32::try_from(list.len()).unwrap().to_le_bytes());
                for s in list {
                    field(&mut data, s)
                }
                data.push(answer.is_some() as u8);
                field(&mut data, answer.as_deref().unwrap_or(""));
                data.extend(near.spent().to_le_bytes());
                data.extend(near.balance().to_le_bytes());
            }
            for b in data {
                print!("{b:02x}")
            }
            println!();
        }
    }
    for count in 0..=10 {
        for total in [0, 1, 8, 9, 100, usize::MAX] {
            let items = (0..count).map(|x| format!("item_{x}")).collect::<Vec<_>>();
            let answer = some_of(items.clone().into_iter(), total);
            let mut data = vec![8, count];
            data.extend(total.to_le_bytes());
            for name in items {
                field(&mut data, &name)
            }
            field(&mut data, &answer);
            for b in data {
                print!("{b:02x}")
            }
            println!();
        }
    }
}

pub fn generate() {
    use crate::{k, random};
    let mut seed = 0xa5b55774e621;
    let words = [
        "", "a", "z", "å", "中", "😀", "ab", "ax", "aaa", "aaab", "ñβ", "e\u{301}", "x\0", "a\n",
        "A", "B", "a:b",
    ];
    let mut count = 0;
    for _ in 0..1_000_000 {
        let flag = random(&mut seed) % 3;
        let seeds = Seeds(match flag {
            1 => Some(Seed::NearPastTwo),
            2 => Some(Seed::NearUnbounded),
            _ => None,
        });
        let mut state = [0; 6];
        let bytes = random(&mut seed) as u64;
        let model = Near::new(bytes, seeds);
        assert!(k::st_near_init(bytes, flag as u64, &mut state).unwrap());
        let word = words[random(&mut seed) % words.len()];
        let list: Vec<_> = (0..random(&mut seed) % 9)
            .map(|_| words[random(&mut seed) % words.len()])
            .collect();
        let expected = nearest(word, list.iter().copied(), &model);
        let mut winner = Vec::new();
        let mut status = -3;
        for c in &list {
            status = k::st_search(
                &mut state,
                word.as_bytes(),
                c.as_bytes(),
                false,
                &mut winner,
            )
            .unwrap();
            if status == -4 {
                winner.resize(c.len(), 0);
                status = k::st_search(
                    &mut state,
                    word.as_bytes(),
                    c.as_bytes(),
                    false,
                    &mut winner,
                )
                .unwrap();
            }
            if status != -3 {
                break;
            }
        }
        if status == -3 {
            status = k::st_search(&mut state, word.as_bytes(), &[], true, &mut winner).unwrap()
        }
        assert!(status >= -1, "{word:?} {list:?} {status}");
        let actual =
            (status >= 0).then(|| std::str::from_utf8(&winner[..status as usize]).unwrap());
        assert_eq!(
            (expected.as_deref(), model.spent(), model.balance()),
            (actual, state[3], state[2]),
            "{flag} {word:?} {list:?}"
        );
        count += 1;
    }
    println!("{count}");
}
