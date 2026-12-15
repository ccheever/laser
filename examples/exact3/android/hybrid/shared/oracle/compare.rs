use std::collections::BTreeSet;
mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

fn next(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}

fn main() {
    let mut state = 0x1457bb3f;
    let mut live = BTreeSet::new();
    let mut bank = vec![u32::MAX];
    let mut events = [0; 20];
    let mut order = [0; 20];
    let mut words = Vec::new();
    let mut flags = Vec::new();
    let mut cases = 0;
    let mut short = 0;
    let mut clears = 0;
    let mut growths = 0;
    assert!(!k::ah_live_reset(&mut []).unwrap());
    assert!(!k::ah_live_publish(&mut [], &[], &[]).unwrap());
    for i in 0..1_000_000 {
        if i % 127 == 0 {
            live.clear();
            assert!(k::ah_live_reset(&mut bank).unwrap());
            clears += 1;
        }
        let length = next(&mut state) as usize % 21;
        let input = &mut events[..length];
        for id in input.iter_mut() {
            let v = next(&mut state);
            *id = match v % 7 {
                0 => 0,
                1 => u32::MAX,
                2 => v,
                _ => v % 32,
            };
        }
        let mut union = live.clone();
        union.extend(input.iter().copied());
        words.resize(live.len() + union.len(), 0);
        let got = k::ah_live_index(&bank, input, &mut order, &mut words).unwrap();
        assert_eq!(got, ((union.len() as u64) << 32) | live.len() as u64, "{i} {input:?}");
        let (ids, prior) = words.split_at(union.len());
        assert!(ids.iter().eq(union.iter()) && prior.iter().eq(live.iter()), "{i} {input:?}");
        flags.clear();
        flags.extend(ids.iter().map(|_| next(&mut state) & 7));
        let wanted = ids.iter().zip(&flags).filter(|(_, f)| **f & 1 != 0).count();
        if wanted > 0 && i % 17 == 0 && wanted > live.len() {
            let mut tight = bank.clone();
            tight.resize(wanted, 0);
            let before = tight.clone();
            assert!(!k::ah_live_publish(&mut tight, ids, &flags).unwrap());
            assert_eq!(tight, before, "{i} {input:?}");
            short += 1;
        }
        if bank.len() <= wanted {
            bank.resize(wanted + 1, 0);
            growths += 1;
        }
        assert!(k::ah_live_publish(&mut bank, ids, &flags).unwrap());
        live.clear();
        for (&id, &bits) in ids.iter().zip(&flags) {
            if bits & 1 != 0 {
                live.insert(id);
            }
        }
        assert_eq!(bank[0] as usize, live.len(), "{i} {input:?}");
        assert!(bank[1..1+live.len()].iter().eq(live.iter()), "{i} {input:?}");
        let id = input.first().copied().unwrap_or(0);
        assert_eq!(k::ah_live_has(&bank, id).unwrap(), live.contains(&id), "{i} {input:?}");
        cases += 1;
    }
    println!("{cases} {short} {clears} {growths}");
}
