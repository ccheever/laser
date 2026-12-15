use exact_data_seam::{DataError, DataSource, Value};
mod k {
    include!(env!("K_ABI"));
}
mod reference {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"));
    pub(super) fn call(name: &str, args: &[Value]) -> Result<Value, DataError> {
        DuoData.query(name, args)
    }
}
fn main() {
    let mut buffer = vec![0; 131072];
    let mut seed = 67231u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let mut counts = [0u32; 4];
    let names = [
        "arrangementSupport",
        "items",
        "imageRows",
        "document",
        "feed",
        "keyboardRows",
    ];
    for i in 0..1_000_000 {
        let mut s = names[(next() >> 16) as usize % names.len()]
            .as_bytes()
            .to_vec();
        if i % 5 != 0 {
            s.truncate((next() as usize >> 16) % (s.len() + 1));
            for _ in 0..next() % 10 {
                s.push((next() >> 24) as u8)
            }
            if i % 2 == 0 {
                s.push(i as u8)
            }
        }
        if i == 1 {
            s.resize(131073, b'a')
        }
        let args = &[Value::Unit, Value::Bool(true)][..if i % 5 == 0 && i % 4095 != 0 {
            1
        } else {
            i % 3
        }];
        let got = k::duo_answer(&s, args.len() as u32, &mut buffer).unwrap();
        let direct = k::duo_query(&s, args.len() as u32, u32::MAX, 1664525, &mut buffer).unwrap();
        assert_eq!(direct, got, "case {i}: {s:?}");
        let expected = match std::str::from_utf8(&s) {
            Err(_) => {
                counts[0] += 1;
                -5
            }
            Ok(name) => match reference::call(name, args) {
                Ok(value) => {
                    counts[1] += 1;
                    let bytes = value.to_bytes();
                    assert!(bytes.len() <= k::duo_loan(&s).unwrap() as usize);
                    assert!(
                        got >= 0 && &buffer[..got as u32 as usize] == bytes.as_slice(),
                        "case {i}: {s:?}"
                    );
                    got
                }
                Err(DataError::BadArguments(msg)) => {
                    counts[2] += 1;
                    let len = k::duo_bad_arguments(&mut buffer).unwrap() as usize;
                    assert_eq!(&buffer[..len], msg.as_bytes(), "{s:?}");
                    -3
                }
                Err(DataError::UnknownSource(msg)) => {
                    counts[3] += 1;
                    assert_eq!(msg, name);
                    -2
                }
                other => panic!("case {i}: {s:?} {other:?}"),
            },
        };
        assert_eq!(got, expected, "case {i}: {s:?} {args:?}");
    }
    for entry in ["duo_answer", "duo_query"] {
        println!(
            "{entry} {} {} {} {}",
            counts[0], counts[1], counts[2], counts[3]
        );
    }
}
