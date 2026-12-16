#![allow(dead_code)]
include!(env!("STORE_OWNER"));

// Rust Tie keys are Strings. The generated entry can also receive arbitrary
// bytes. Compare the boundary with the exact language accepted by str.
fn key_cases() {
    let mut owner = host::Session::new(1).unwrap();
    owner.create(0).unwrap();
    let seed = 0x71e55eed_u32;
    let mut state = seed;
    let (mut accepted, mut refused) = (0, 0);
    for case in 0..1_000_000_u32 {
        let mut key = [0; 12];
        let mut n = 0;
        for _ in 0..3 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            if state & 4 == 0 {
                key[n] = (state >> 24) as u8;
                n += 1;
            } else {
                let ch = char::from_u32((state >> 5) % 0x110000).unwrap_or('\0');
                n += ch.encode_utf8(&mut key[n..]).len();
            }
        }
        let len = match case % 4 {
            0 => (state as usize >> 16) % (n + 1),
            1 => {
                key[0] = (case >> 2) as u8;
                n
            }
            _ => n,
        };
        let bytes = &key[..len];
        let expected = std::str::from_utf8(bytes).is_ok();
        let found = owner.gs_note(0, case, 1, 2, bytes).unwrap();
        assert_eq!(found, expected, "key {case} {bytes:?}");
        assert_eq!(owner.gs_notes(0).unwrap(), u32::from(expected), "key {case} {bytes:?}");
        if found {
            accepted += 1;
            let mut out = [0; 12];
            assert_eq!(owner.gs_header(0, 0).unwrap(), u64::from(case) << 32 | len as u64);
            assert!(owner.gs_copy(0, 0, &mut out[..len]).unwrap());
            assert_eq!(&out[..len], bytes, "key {case}");
            assert!(owner.gs_taken(0).unwrap());
        } else {
            refused += 1;
        }
    }
    println!("{seed},{accepted},{refused}");
}

fn main() {
    key_cases();
    let mut s = host::Session::new(2).unwrap();
    s.create(0).unwrap();
    s.create(1).unwrap();
    let mut charges = [u64::MAX; 4];
    assert!(s.gs_load_charges(0, u32::MAX, &mut charges).unwrap());
    assert_eq!(charges, [0; 4]);
    assert!(!s.gs_load_charges(0, 0, &mut charges).unwrap());
    assert!(!s.gs_load_charges(0, u32::MAX, &mut charges[..3]).unwrap());
    assert_eq!(s.gs_save_charges(0, u32::MAX, &[1,2,3]).unwrap(), u32::MAX);
    assert_eq!(s.gs_save_charges(0, 0, &[1,2,3,4]).unwrap(), u32::MAX);
    for i in 0..64 {
        let v = u64::from(i);
        assert_eq!(s.gs_save_charges(0, u32::MAX, &[v, v+64, v+128, v+192]).unwrap(), i);
    }
    assert!(!s.gs_load_charges(0, 0, &mut charges[..3]).unwrap());
    assert!(!s.gs_load_charges(0, 64, &mut charges).unwrap());
    assert_eq!(s.gs_save_charges(0, 64, &[1,2,3,4]).unwrap(), u32::MAX);
    assert!(!s.gs_load_charges(1, 0, &mut charges).unwrap());
    assert_eq!(s.gs_save_charges(1, u32::MAX, &[4,8,9,10]).unwrap(), 0);
    for i in (0..64).rev() {
        let v = u64::from(i);
        assert!(s.gs_load_charges(0, i, &mut charges).unwrap());
        assert_eq!(charges, [v, v+64, v+128, v+192]);
        assert_eq!(s.gs_save_charges(0, i, &[1,2,v,u64::MAX]).unwrap(), i);
        assert!(s.gs_load_charges(0, i, &mut charges).unwrap());
        assert_eq!(charges, [1,2,v,u64::MAX]);
    }
    assert!(s.gs_load_charges(1, 0, &mut charges).unwrap());
    assert_eq!(charges, [4,8,9,10]);
    let mut settings = [u64::MAX; 4];
    assert!(s.gs_settings(0, &mut settings).unwrap());
    assert_eq!(settings, [0; 4]);
    assert!(!s.gs_settings(0, &mut settings[..3]).unwrap());
    assert!(!s.gs_install_settings(0, &settings[..3]).unwrap());
    assert!(!s.gs_inject(0, 77, true).unwrap());
    assert!(!s.gs_inject(0, 8, false).unwrap());
    assert!(s.gs_permute(0, u64::MAX, true).unwrap());
    assert!(s.gs_inject(0, 2, false).unwrap());
    assert!(s.gs_inject(0, 76, true).unwrap());
    assert!(s.gs_settings(0, &mut settings).unwrap());
    assert_eq!(settings, [4, 4096, u64::MAX, 1]);
    assert!(s.gs_install_settings(1, &settings).unwrap());
    assert!(s.gs_fault(1, 2).unwrap() && s.gs_fault(1, 76).unwrap());
    let mut installed = [0; 4];
    assert!(s.gs_settings(1, &mut installed).unwrap());
    assert_eq!(installed, settings);
    let enabled_zero = [7, 19, 0, 1];
    assert!(s.gs_install_settings(1, &enabled_zero).unwrap());
    assert!(s.gs_settings(1, &mut installed).unwrap());
    assert_eq!(installed, enabled_zero);
    for line in include_str!("../base/vectors.csv").lines().filter(|l| l.starts_with("counter,")) {
        let w: Vec<u64> = line.split(',').skip(1).map(|x| x.parse().unwrap()).collect();
        let n = w[0] as usize;
        let mut bank = [0; 39];
        assert!(s.gs_count(0, n as u32, w[2]).unwrap());
        assert!(s.gs_snapshot(0, &mut bank).unwrap());
        assert_eq!(bank[n], w[4]);
        assert!(s.gs_reset(0).unwrap());
        assert!(s.gs_snapshot(0, &mut bank).unwrap());
        assert_eq!(bank, [0; 39]);
    }
    let mut i = 0;
    for line in include_str!("vectors.csv").lines() {
        let words: Vec<_> = line.split(',').collect();
        if words[0] == "clear" {
            assert_eq!(s.gs_notes(0).unwrap(), i);
            assert!(s.gs_taken(0).unwrap());
            assert_eq!(s.gs_notes(0).unwrap(), 0);
            i = 0;
            continue;
        }
        let num = |k: usize| words[k].parse::<u64>().unwrap();
        let (a, b) = (num(2) << 32 | num(3), num(4) << 32 | num(5));
        let key: Vec<u8> = (0..words[6].len()).step_by(2)
            .map(|j| u8::from_str_radix(&words[6][j..j + 2], 16).unwrap()).collect();
        if words[0] == "add" {
            assert!(s.gs_note(0, num(1) as u32, a, b, &key).unwrap());
        } else {
            assert_eq!(s.gs_header(0, i).unwrap(), num(1) << 32 | key.len() as u64);
            assert_eq!(s.gs_party(0, i, false).unwrap(), a);
            assert_eq!(s.gs_party(0, i, true).unwrap(), b);
            let mut out = vec![0; key.len()];
            assert!(s.gs_copy(0, i, &mut out).unwrap());
            assert_eq!(out, key);
            i += 1;
        }
    }
}
