#![allow(dead_code)]
include!(env!("STORE_OWNER"));

fn main() {
    let mut s = host::Session::new(2).unwrap();
    s.create(0).unwrap();
    s.create(1).unwrap();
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
