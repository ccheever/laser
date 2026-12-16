// The host owns the session and opaque view indices. The original game's
// observations are read from the stock vectors, never passed back as state.
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("SEALED_ABI"));
}
use k::host::Session;
fn inspect(s: &mut Session, index: u32) -> [u64; 6] {
    let mut out = [u64::MAX; 6];
    assert!(s.inspect(0, index, &mut out).unwrap());
    out
}
fn game(kind: u64, setup: u32) -> Session {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    assert!(!s.seal(0, 0, false, 0, &[], &mut [0; 4]).unwrap());
    assert!(s.begin(0, kind, setup).unwrap());
    assert!(!s.begin(0, kind, setup).unwrap());
    assert_eq!(inspect(&mut s, 0), [setup as u64, setup as u64, 0, 0, 0, 0]);
    s
}
fn arguments(v: &[u64]) {
    let mut s = game(0, v[0] as u32);
    assert!(s.admit(0, 0, v[1] as u32, 0).unwrap());
    assert_eq!(inspect(&mut s, 0)[1], v[3]);
    let opened = s.capture(0, 0).unwrap();
    assert_eq!(inspect(&mut s, opened), [v[0], v[4], 0, 0, 0, 0]);
    assert!(!s.read(0, opened, &mut []).unwrap());
    let current = inspect(&mut s, opened)[1] as u32;
    let mut loaded = game(0, current);
    assert_eq!(inspect(&mut loaded, 0)[1], v[5]);
    assert!(s.release(0, 0).unwrap());
    assert!(!s.restore(0, opened, 0).unwrap());
    assert!(!s.restore(0, 0, opened).unwrap());
    assert!(s.release(0, opened).unwrap());
}
fn blob(v: &[u64]) {
    let mut s = game(v[0], v[1] as u32);
    let count = v[1] as usize;
    let fill = v[3] as u8;
    let mut scratch = vec![0; count + 4];
    assert!(!s
        .seal(0, fill, false, 0, &[], &mut scratch[..count + 3])
        .unwrap());
    assert!(s.seal(0, fill, false, 0, &[], &mut scratch).unwrap());
    assert!(!s.seal(0, fill, false, 0, &[], &mut scratch).unwrap());
    let mut supplied = game(v[0], 0);
    let mut tmp = vec![0; scratch.len()];
    assert!(!supplied
        .seal(0, 0, true, v[4] ^ 1, &scratch, &mut tmp)
        .unwrap());
    assert_eq!(inspect(&mut supplied, 0), [0; 6]);
    assert!(supplied.seal(0, 0, true, v[4], &scratch, &mut tmp).unwrap());
    assert_eq!(inspect(&mut supplied, 0), [0, 0, v[4], 1, v[5], 1]);
    scratch.fill(0);
    tmp.fill(0);
    assert!(supplied.read(0, 0, &mut tmp[..count]).unwrap());
    assert_eq!(tmp[..count], vec![fill; count]);
    assert!(supplied.release(0, 0).unwrap());
    assert!(s.admit(0, 0, v[2] as u32, 2).unwrap());
    assert!(!s.admit(0, 0, 43, 1).unwrap());
    let cp = s.capture(0, 0).unwrap();
    let opened = s.capture(0, cp).unwrap();
    let fork = s.capture(0, 0).unwrap();
    assert_eq!([cp, opened, fork], [1, 2, 3]);
    for index in [0, cp, opened, fork] {
        assert_eq!(inspect(&mut s, index), [v[1], v[2], v[4], 4, v[5], 1]);
    }
    assert!(s.admit(0, 0, 91, 3).unwrap());
    assert_eq!(inspect(&mut s, 0)[1], 91);
    assert!(s.restore(0, 0, cp).unwrap());
    assert_eq!(inspect(&mut s, 0)[1], v[2]);
    for index in [cp, 0, opened] {
        assert!(s.release(0, index).unwrap());
        assert!(!s.release(0, index).unwrap());
        assert!(!s.inspect(0, index, &mut [0; 6]).unwrap());
        assert!(!s.admit(0, index, 0, 0).unwrap());
        assert_eq!(s.capture(0, index).unwrap(), u32::MAX);
        assert!(!s.restore(0, fork, index).unwrap());
        assert!(!s.read(0, index, &mut scratch[..count]).unwrap());
    }
    let final_state = inspect(&mut s, fork);
    assert_eq!(final_state, [v[1], v[2], v[4], 1, v[5], 1]);
    assert!(!s.read(0, fork, &mut scratch).unwrap());
    assert!(s.read(0, fork, &mut scratch[..count]).unwrap());
    assert_eq!(scratch[..count], vec![fill; count]);
    assert_eq!((scratch[0] as u64, scratch[count - 1] as u64), (v[6], v[7]));
    assert!(s.release(0, fork).unwrap());
    // Rebuild after restoring the two words. A changed argument must
    // never select a different size or change the sealed digest.
    let mut loaded = game(v[0], final_state[0] as u32);
    assert!(loaded.admit(0, 0, final_state[1] as u32, 2).unwrap());
    assert!(loaded.seal(0, fill, false, 0, &[], &mut scratch).unwrap());
    assert_eq!(inspect(&mut loaded, 0), final_state);
}
fn main() {
    churn();
    let mut cases = 0;
    for line in std::fs::read_to_string("vectors").unwrap().lines() {
        let mut words = line.split_whitespace();
        let kind = words.next().unwrap();
        if !matches!(kind, "origins" | "sealed") {
            continue;
        }
        let v: Vec<u64> = words.map(|s| s.parse().unwrap()).collect();
        if kind == "origins" {
            arguments(&v)
        } else {
            blob(&v)
        }
        cases += 1;
    }
    let mut s = game(u64::MAX, 0);
    assert!(!s.admit(0, 1, 0, 0).unwrap());
    assert!(!s.inspect(0, 0, &mut [0; 5]).unwrap());
    assert!(!s.inspect(0, 1, &mut [0; 6]).unwrap());
    assert!(!s.restore(0, 0, 1).unwrap());
    assert!(!s.restore(0, 1, 0).unwrap());
    assert!(!s.release(0, 1).unwrap());
    assert!(!s.read(0, 1, &mut []).unwrap());
    assert_eq!(s.capture(0, 1).unwrap(), u32::MAX);
    assert!(s.seal(0, 0, false, 0, &[], &mut [0; 4]).unwrap());
    assert!(s.read(0, 0, &mut []).unwrap());
    assert_eq!(inspect(&mut s, 0)[3..], [1, 0, 1]);
    assert!(s.release(0, 0).unwrap());
    assert!(!s.seal(0, 1, false, 0, &[], &mut [0; 4]).unwrap());
    assert!(cases >= 11);
    println!("{cases}");
}

// Vary the order of captures, argument updates and releases. An index
// in the model names one independent current value and one shared Blob.
fn churn() {
    let mut x = 0x5ca1_ed37_9b6f_2a01u64;
    let mut total = 0;
    for round in 0..100 {
        let n = round % 31;
        let mut s = game(x, n);
        let mut scratch = vec![0; n as usize + 4];
        assert!(s.seal(0, 13, false, 0, &[], &mut scratch).unwrap());
        let mut values = vec![Some(n)];
        let mut claims = 1;
        for tick in 1..=1000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let at = x as usize % values.len();
            let index = at as u32;
            let v = values[at];
            match (x >> 27) % 4 {
                0 => {
                    let src = if v.is_some() { index } else { 0 };
                    let next = s.capture(0, src).unwrap();
                    assert_eq!(next as usize, values.len());
                    values.push(values[src as usize]);
                    claims += 1;
                }
                1 => {
                    assert_eq!(s.admit(0, index, x as u32, tick).unwrap(), v.is_some());
                    if v.is_some() {
                        values[at] = Some(x as u32)
                    }
                }
                2 => {
                    let src = (x >> 32) as usize % values.len();
                    let ok = v.is_some() && values[src].is_some();
                    assert_eq!(s.restore(0, index, src as u32).unwrap(), ok);
                    if ok {
                        values[at] = values[src]
                    }
                }
                _ if at != 0 => {
                    assert_eq!(s.release(0, index).unwrap(), v.is_some());
                    if values[at].take().is_some() {
                        claims -= 1
                    }
                }
                _ => {}
            }
            if let Some(active) = values[at] {
                let info = inspect(&mut s, index);
                assert_eq!(
                    (info[0], info[1], info[3]),
                    (n as u64, active as u64, claims),
                    "round {round} tick {tick}"
                );
            }
            total += 1;
        }
    }
    assert_eq!(total, 100000);
    std::fs::write("churn.count", total.to_string()).unwrap();
}
