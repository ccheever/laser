#![allow(dead_code)]
include!(env!("STORE_OWNER"));
use host::Session;
const NONE: u32 = u32::MAX;

fn fresh_session() -> Session {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    s
}

fn main() {
    // Exercise the actual owner initialization and entry points. The K
    // transition tests already check pending-drop and refusal details.
    let mut suite = include_str!("vectors.csv").lines();
    while let Some(start) = suite.next() {
        let mut s = fresh_session();
        let init: Vec<u32> = start.split(',').skip(1).map(|x| x.parse().unwrap()).collect();
        let pages = init[1].div_ceil(init[0]) as usize;
        let mut live: Vec<_> = (0..pages).map(|_| s.gs_alloc(0).unwrap() as u32).collect();
        let mut held = vec![NONE; pages];
        let mut prior = held.clone();
        for _ in 0..init[2] {
            let step: Vec<u32> = suite.next().unwrap().split(',').skip(1).map(|x| x.parse().unwrap()).collect();
            let (mut copied, mut allocated) = (0, 0);
            if step[0] == 0 { assert!(s.gs_retain_table(0, &live).unwrap()); }
            if step[0] == 3 { assert!(s.gs_retain_table(0, &held).unwrap()); }
            for p in 0..pages {
                let retire = match step[0] {
                    0 => {
                        std::mem::replace(&mut held[p], live[p])
                    }
                    1 if s.gs_shared(0, live[p]).unwrap() => {
                        let grant = s.gs_alloc(0).unwrap();
                        copied += 1;
                        allocated += (grant >> 32) as u32;
                        std::mem::replace(&mut live[p], grant as u32)
                    }
                    2 => std::mem::replace(&mut held[p], NONE),
                    3 if held[p] != NONE => {
                        let slot = std::mem::replace(&mut live[p], held[p]);
                        std::mem::replace(&mut prior[p], slot)
                    }
                    4 => std::mem::replace(&mut prior[p], NONE),
                    _ => NONE,
                };
                if retire != NONE {
                    match s.gs_release(0, retire).unwrap() {
                        1 => (),
                        2 => assert_eq!(s.gs_finish(0, retire).unwrap(), 1),
                        _ => panic!("unexpected release"),
                    }
                }
            }
            assert_eq!([copied, allocated, copied * init[0] * 4], step[1..]);
        }
    }
    let mut s = fresh_session();
    for i in 0..1025 {
        assert_eq!(s.gs_alloc(0).unwrap(), 1 << 32 | i);
    }
    assert!(s.gs_retain(0, 0).unwrap());
    assert!(s.gs_shared(0, 0).unwrap());
    assert_eq!(s.gs_release(0, 0).unwrap(), 1);
    assert!(s.gs_retain_table(0, &[]).unwrap());
    assert!(!s.gs_retain_table(0, &[0, NONE, 1024, 0, 1025]).unwrap());
    assert!(!s.gs_shared(0, 0).unwrap());
    assert!(!s.gs_shared(0, 1024).unwrap());
    for i in 0..1025 {
        assert_eq!(s.gs_release(0, i).unwrap(), 2);
        assert_eq!(s.gs_finish(0, i).unwrap(), if i < 1024 { 1 } else { 2 });
    }
    for i in (0..1024).rev() {
        assert_eq!(s.gs_drain(0).unwrap(), i);
    }
    assert_eq!(s.gs_drain(0).unwrap(), NONE);
}
