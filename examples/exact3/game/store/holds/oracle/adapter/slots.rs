#![allow(dead_code)]
include!(env!("STORE_OWNER"));

fn main() {
    let mut owner = host::Session::new(1).unwrap();
    owner.create(0).unwrap();
    let none = u32::MAX;
    assert_eq!(owner.gs_held(0, 0, 0).unwrap(), none);
    assert_eq!(owner.gs_acquire(0, 19, false, true, &[], 0, 0).unwrap(), 0);
    assert_eq!(owner.gs_held(0, 0, 0).unwrap(), 19);
    assert_eq!(owner.gs_held(0, 0, 1).unwrap(), 0);
    assert_eq!(owner.gs_acquire(0, none, true, true, &[7,9,12], 2, 5).unwrap(), 2 << 32);
    for (i, word) in [none, 1, 3, 2, 5, 7, 9, 12, none].into_iter().enumerate() {
        assert_eq!(owner.gs_held(0, 1, i as u32).unwrap(), word);
    }
    for (request, answer, expected) in [
        (0, 0, 7u64<<32 | 2), (2, 0, 7u64<<32 | 3), (3, 0, 0),
        (2, 1, 9u64<<32 | 6), (6, 1, 0), (6, 0, 12u64<<32 | 10),
        (10, 0, 12u64<<32 | 11), (11, 1, 1),
    ] {
        assert_eq!(owner.gs_probe(0, 1, request, answer).unwrap(), expected);
    }
    assert_eq!(owner.gs_resume(0, 0, 0, 1).unwrap(), 1);
    assert_eq!(owner.gs_release(0, 0).unwrap(), 2);
    assert_eq!(owner.gs_held(0, 0, 1).unwrap(), none);
    assert_eq!(owner.gs_probe(0, 0, 0, 0).unwrap(), none as u64);
    assert_eq!(owner.gs_probe(0, 1, 0, 0).unwrap(), 7u64<<32 | 2);
    assert_eq!(owner.gs_probe(0, 2, 0, 0).unwrap(), none as u64);
    assert_eq!(owner.gs_held(0, 1, 5).unwrap(), 7);
    assert_eq!(owner.gs_release(0, 1).unwrap(), 0);
    assert_eq!(owner.gs_held(0, 1, 5).unwrap(), none);
}
