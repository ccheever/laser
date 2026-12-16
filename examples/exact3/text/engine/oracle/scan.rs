//! Replay the recorded Rust answers against the generated native scan owner.
#[allow(dead_code, unused_imports)]
mod api {
    include!(concat!(env!("TMPDIR"), "/scan/scan.rs"));
}
use api::host::Session;

#[cfg(windows_test)]
#[path = "adapter/scan.rs"]
mod windows;

#[cfg(windows_test)]
fn replay_windows(
    text: &[u8],
    mode: u32,
    seed: &[u32],
    steps: u32,
    credit: u32,
    trace: &[u32],
    expected: &[u32],
) {
    let mut s = windows::Scan::begin(
        std::str::from_utf8(text).unwrap(),
        if mode == 5 { 1 } else { mode },
        seed,
        mode >= 4,
        steps as u8,
    );
    let mut rows = Vec::new();
    let mut reply = false;
    for &event in trace {
        let status = s.poll(reply, &mut rows, |r| r.to_vec());
        if event == u32::MAX {
            assert_eq!(status, 1);
        } else {
            assert_eq!(status, 2);
            assert_eq!(s.request(), event as usize);
            reply = event % 2 == 0;
        }
    }
    assert_eq!(s.poll(reply, &mut rows, |r| r.to_vec()), 0);
    assert_eq!(s.steps(), credit as u8);
    assert!(rows
        .into_iter()
        .flatten()
        .eq(expected.iter().copied().map(u64::from)));
}

fn new_session() -> Session {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    s
}

fn take<'a>(data: &mut &'a [u8], n: usize) -> &'a [u8] {
    let (head, tail) = data.split_at(n);
    *data = tail;
    head
}
fn word(data: &mut &[u8]) -> u32 {
    u32::from_le_bytes(take(data, 4).try_into().unwrap())
}

fn compare(s: &mut Session, expected: &[u32]) {
    assert_eq!(s.published(0).unwrap(), expected.len() as i64);
    let mut actual = vec![0; expected.len()];
    assert!(s.read(0, 0, &mut actual).unwrap());
    assert_eq!(expected, actual);
    assert!(!s.read(0, expected.len() as u32, &mut [0]).unwrap());
    assert!(!s.read(0, u32::MAX, &mut []).unwrap());
    assert_eq!(s.advance(0, &[], false, u32::MAX).unwrap(), -3);
}

fn run(text: &[u8], mode: u32, seed: &[u32], expected: &[u32]) {
    let mut s = new_session();
    assert!(s.begin(0, text, mode, seed, false, 3).unwrap());
    assert!(!s.begin(0, text, mode, seed, false, 4).unwrap());
    let n = expected.len() as u32;
    if n != 0 {
        assert_eq!(s.advance(0, text, false, n - 1).unwrap(), -2);
        assert_eq!(s.steps(0).unwrap(), 3);
        assert_eq!(s.published(0).unwrap(), -1);
        assert!(!s.read(0, 0, &mut []).unwrap());
    }
    assert_eq!(s.advance(0, text, false, n).unwrap(), 0);
    compare(&mut s, expected);
}

fn cases(path: &str, mode: u32) -> usize {
    let contents = std::fs::read(path).unwrap();
    let mut data = contents.as_slice();
    let mut cases = 0;
    while !data.is_empty() {
        let (mut steps, mut events, mut credit) = (0, 0, 0);
        if mode == 4 {
            steps = word(&mut data);
            credit = word(&mut data);
        } else if mode == 5 {
            steps = word(&mut data);
            events = word(&mut data) - 1;
            credit = word(&mut data);
        }
        let bytes = word(&mut data) as usize;
        if mode == 4 {
            events = word(&mut data);
        }
        let n = word(&mut data);
        let seed: Vec<_> = (0..if mode == 3 { 3 } else { 0 })
            .map(|_| word(&mut data))
            .collect();
        let text = take(&mut data, bytes);
        let trace: Vec<_> = (0..events)
            .map(|_| if mode == 4 { word(&mut data) } else { u32::MAX })
            .collect();
        let stride = match mode {
            3 => 8,
            4 => 2,
            _ => 1,
        };
        let expected: Vec<_> = (0..n * stride).map(|_| word(&mut data)).collect();
        if mode == 1 {
            take(
                &mut data,
                std::str::from_utf8(text).unwrap().chars().count(),
            );
        }
        #[cfg(windows_test)]
        replay_windows(text, mode, &seed, steps, credit, &trace, &expected);
        if mode < 4 {
            run(text, mode, &seed, &expected);
            if seed == [u32::MAX, u32::MAX, 63] {
                let offsets: Vec<_> = expected.iter().step_by(8).copied().collect();
                run(text, 2, &[], &offsets);
                #[cfg(windows_test)]
                replay_windows(text, 2, &[], 0, 0, &[], &offsets);
            }
        } else {
            let mut s = new_session();
            let op = if mode == 4 { 4 } else { 1 };
            assert!(s.begin(0, text, op, &[], true, steps as u8).unwrap());
            let mut strict = false;
            for event in trace {
                let got = s.advance(0, text, strict, u32::MAX).unwrap();
                assert_eq!(s.published(0).unwrap(), -1);
                assert!(!s.read(0, 0, &mut []).unwrap());
                if event == u32::MAX {
                    assert_eq!(got, 1);
                    assert_eq!(s.request(0).unwrap(), -1);
                } else {
                    assert_eq!(got, 2);
                    assert_eq!(s.request(0).unwrap(), event as i64);
                    strict = event % 2 == 0;
                }
            }
            assert_eq!(s.advance(0, text, strict, u32::MAX).unwrap(), 0);
            assert_eq!(s.steps(0).unwrap(), credit as u8);
            compare(&mut s, &expected);
        }
        cases += 1;
    }
    cases
}

fn main() {
    let mut s = new_session();
    assert!(!s.begin(0, &[0xc0, 0x80], 1, &[], false, 0).unwrap());
    assert!(!s.begin(0, b"", 0, &[], false, 0).unwrap());
    assert!(!s.begin(0, b"", 5, &[], false, 0).unwrap());
    for seed in [
        [0xd800, 0, 0],
        [0, 0x1000_0000, 0],
        [0, 0, 49],
        [0, 0, 1024],
        [0, 49 << 21, 0],
    ] {
        assert!(!s.begin(0, b"", 3, &seed, false, 0).unwrap());
    }
    assert!(!s.begin(0, b"", 3, &[1, 2], false, 0).unwrap());
    assert!(!s.begin(0, b"", 1, &[1, 2, 3], false, 0).unwrap());
    assert_eq!(s.advance(0, b"", false, 3).unwrap(), -3);
    let mut ascii = new_session();
    assert!(ascii.begin(0, b"xyz", 1, &[], true, 255).unwrap());
    assert_eq!(ascii.advance(0, b"xyz", false, 4).unwrap(), 1);
    assert_eq!(ascii.steps(0).unwrap(), 2);
    assert_eq!(ascii.advance(0, b"xyz", false, 4).unwrap(), 0);
    compare(&mut ascii, &[0, 1, 2, 3]);
    let mut cancellations = 0;
    for mode in [1, 4] {
        let bytes = vec![b'x'; 8192];
        for polls in [0, 1, 2, 15] {
            let mut s = new_session();
            assert!(s.begin(0, &bytes, mode, &[], true, 0).unwrap());
            assert_eq!(s.advance(0, b"", false, 0).unwrap(), -3);
            for _ in 0..polls {
                assert_eq!(s.advance(0, &bytes, false, u32::MAX).unwrap(), 1);
            }
            assert_eq!(s.published(0).unwrap(), -1);
            s.destroy(0).unwrap();
            s.create(0).unwrap();
            assert_eq!(s.published(0).unwrap(), -1);
            #[cfg(windows_test)]
            {
                // Retain a counted value for every emitted row. Cancelling
                // while a checkpoint is pending must release all of them.
                let live = std::rc::Rc::new(());
                {
                    let mut scan = windows::Scan::begin(
                        std::str::from_utf8(&bytes).unwrap(),
                        mode,
                        &[],
                        true,
                        0,
                    );
                    let mut private = Vec::new();
                    for _ in 0..polls {
                        assert_eq!(scan.poll(false, &mut private, |_| live.clone()), 1);
                    }
                    assert_eq!(std::rc::Rc::strong_count(&live), 1 + private.len());
                    if polls > 1 {
                        assert!(!private.is_empty());
                    }
                }
                assert_eq!(std::rc::Rc::strong_count(&live), 1);
                assert_eq!(
                    windows::Scan::synchronous("x", 1, &[], |row| row[0]),
                    [0, 1]
                );
            }
            cancellations += 1;
        }
    }
    let mut out = vec![format!("\"cancellations\":{cancellations}")];
    #[cfg(windows_test)]
    out.push(format!("\"window_cancellations\":{cancellations}"));
    for (path, mode) in [
        ("grapheme", 1),
        ("corpus", 1),
        ("line", 3),
        ("line_corpus", 3),
        ("schedule", 5),
        ("tokens", 4),
    ] {
        let n = cases(&format!("{path}.bin"), mode);
        out.push(format!("\"{path}\":{n}"));
    }
    println!("{{{}}}", out.join(","));
}
