use super::*;
fn code(why: Refusal) -> u64 {
    match why.0.as_str() {
        "tick failed; retire the world" => 1,
        "input queue full; retry after a tick" => 2,
        "input queue full; discard the stale physical sample" => 3,
        "post bytes full; shorten or retry after a tick" => 4,
        "invalid pending input; set the envelope aside" => 5,
        "fixture tick refused" => 6,
        _ => panic!("{why:?}"),
    }
}
fn trace(initial: &[u8], text: &str, ops: &[[u64; 6]]) {
    let mut log = vec![0u64; 4096];
    let mut bytes = vec![0u8; 500000];
    let n = ffi::gh_trace(
        initial,
        text.as_bytes(),
        ops.as_flattened(),
        &mut log,
        &mut bytes,
    )
    .unwrap() as usize;
    let mut q = match InputQueue::<u64>::restore(initial) {
        Ok(q) => q,
        Err(e) => {
            assert_eq!(&log[..n], &[code(e)]);
            return;
        }
    };
    let mut expected = vec![0u64];
    let mut data = Vec::new();
    for &[op, at, x, size, fail, stop] in ops {
        let header = expected.len();
        expected.extend([0; 5]);
        let at = HostTime(at);
        let result = match op {
            0 => q.admit(Input::Device { at, event: x }),
            1 => {
                let start = (x >> 32) as usize;
                q.admit(Input::Post {
                    at,
                    text: &text[start..start + size as usize],
                })
            }
            2 | 3 => q.admit(Input::Focus {
                at,
                focused: op == 3,
            }),
            4 => q.admit_released(at, x),
            5 => {
                q.release_devices(|x| x & 1 != 0);
                Ok(())
            }
            6 => q.snapshot().map(|b| {
                expected[header + 3] = b.len() as u64;
                data.extend(b)
            }),
            _ => {
                let offset = std::cell::Cell::new(0);
                let r = q.run_until(
                    at,
                    (x as u32).try_into().unwrap(),
                    size as u8,
                    |t, batch| {
                        offset.set(t as u64);
                        expected.extend([t as u64, batch.len() as u64]);
                        for (at, m) in batch {
                            let fields = match m {
                                Message::Device { event, released } => {
                                    [0, *released as u64, *event]
                                }
                                Message::Post(s) => {
                                    data.extend_from_slice(s.as_bytes());
                                    [1, 0, s.len() as u64]
                                }
                                Message::Focus(b) => [2 + *b as u64, 0, 0],
                            };
                            expected.push(at.0);
                            expected.extend(fields);
                        }
                        if fail == t as u64 {
                            Err(Refusal("fixture tick refused".into()))
                        } else {
                            Ok(())
                        }
                    },
                    || offset.get() == stop,
                );
                let (counts, err) = match r {
                    Ok(c) => (c, Ok(())),
                    Err(e) => (e.inputs, Err(e.why)),
                };
                expected[header + 3] = counts.admitted as u64;
                expected[header + 4] = counts.clamped as u64;
                err
            }
        };
        expected[header] = result.err().map_or(0, code);
        expected[header + 1] = q.occupancy().entries as u64;
        expected[header + 2] = q.occupancy().post_bytes as u64;
    }
    expected.push(data.len() as u64);
    assert_eq!(&log[..n], expected, "{ops:?}");
    assert_eq!(&bytes[..data.len()], data);
}
pub fn compare() {
    let mut seed = 100;
    for i in 0..1000 {
        let mut ops = vec![];
        for j in 0..80 {
            let at = next(&mut seed) % 80;
            let x = (next(&mut seed) >> 32) % 32;
            let op = if j < 12 { x % 5 } else { x % 8 };
            let cmd = match op {
                1 => [1, at, 0, x % 10, 0, 0],
                7 => [
                    7,
                    60,
                    100000000,
                    x % 5,
                    if i % 3 == 0 { 2 } else { 0 },
                    x % 3,
                ],
                _ => [op, at, x, 0, 0, 0],
            };
            ops.push(cmd);
        }
        let initial = if i % 2 == 0 {
            &b"\x82\xff\xff\xff\xff\x02\0\0\0\xc3\xb8"[..]
        } else {
            &b"\x01\x01\0\0\0x"[..]
        };
        trace(initial, "set 12345", &ops);
    }
    let full = "ø".repeat(32768);
    trace(
        &[0],
        &full,
        &[
            [1, 0, 0, 65536, 0, 0],
            [1, 1, 0, 2, 0, 0],
            [6, 0, 0, 0, 0, 0],
            [7, 10, 60, 1, 0, 0],
            [1, 1, 0, 2, 0, 0],
        ],
    );
    let mut ops = vec![[3, 10, 0, 0, 0, 0]; 64];
    ops.extend([
        [1, 1, 0, 0, 0, 0],
        [4, 2, 2, 0, 0, 0],
        [2, 0, 0, 0, 0, 0],
        [2, 1, 0, 0, 0, 0],
        [6, 0, 0, 0, 0, 0],
        [7, 0, 60, 1, 0, 0],
        [1, 0, 0, 0, 0, 0],
    ]);
    trace(&[0], "", &ops);
    let mut reserved = vec![193, 255, 255, 255, 255];
    reserved.extend([0; 256]);
    trace(&reserved, "", &ops);
    reserved[1..5].fill(0);
    trace(&reserved, "", &[]);
    for tail in [
        &b""[..],
        &[0, 0],
        &[66],
        &[1, 255, 255, 255, 255],
        &[1, 1, 0, 0, 0, 255],
        &[1, 3, 0, 0, 0, 0xed, 0xa0, 0x80],
        &[1, 4, 0, 0, 0, 0xf4, 0x90, 0x80, 0x80],
    ] {
        trace(tail, "", &[]);
    }
    println!("1011 queue traces including 80000 seeded operations");
}
