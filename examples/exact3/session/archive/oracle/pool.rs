// Storage stress only. The unmodified module is the integration oracle.
// A VecDeque keeps independent expected records in insertion order.
include!(env!("PORT_BINDINGS"));
use ffi::*;
use std::collections::VecDeque;
fn check(s: &[u64], pool: &[u64], id: u32, w: &[u64], t: &[u8]) {
    let size = ses_archive_extent(s, pool, id).unwrap();
    assert_eq!(size, (w.len() as u64) << 32 | t.len() as u64);
    let mut words = vec![0; w.len()];
    let mut text = vec![0; t.len()];
    assert!(ses_archive_project(s, pool, id, &mut words, &mut text).unwrap());
    assert_eq!(words, w);
    assert_eq!(text, t);
}
fn main() {
    let mut s = vec![];
    let mut pool = vec![];
    let cap = 37;
    let size = ses_archive_begin(&mut s, cap, 2, 7, 9).unwrap();
    s.resize(size as usize, 0);
    assert_eq!(ses_archive_begin(&mut s, cap, 2, 7, 9).unwrap(), 0);
    let mut rows: VecDeque<(Vec<u64>, Vec<u8>)> = VecDeque::new();
    let mut rand = 17983_u64;
    let mut next = || {
        rand = rand.wrapping_mul(6364136223846793005).wrapping_add(1);
        rand >> 16
    };
    let mut spills = 0;
    let mut replaced = 0;
    for i in 0..1_000_000 {
        let ticket = next() % 13;
        let generation = next() % 7;
        let len = (next() % 1100) as usize;
        let t = vec![32 + (next() % 90) as u8; len];
        let w = vec![
            ticket, 7, generation, i, 0, 1, ticket, i, len as u64, 6, 2, 0, 0, 0,
        ];
        let mut need = [0; 2];
        let id = loop {
            let id = ses_archive_retain(&mut s, &mut pool, &w, &t, &mut need).unwrap();
            if id != 0 {
                break id;
            }
            assert!(need[0] == 0 && need[1] > pool.len() as u64);
            pool.resize(need[1] as usize, 0);
        };
        if let Some(at) = rows
            .iter()
            .position(|(v, _)| v[0] == ticket && v[2] == generation)
        {
            replaced += 1;
            rows.remove(at);
        }
        if rows.len() == cap as usize {
            spills += 1;
            let (mut prev, txt) = rows.pop_front().unwrap();
            *prev.last_mut().unwrap() = spills;
            check(&s, &pool, 0, &prev, &txt);
            assert_eq!(ses_archive_spill(&mut s, 0).unwrap(), 0);
        }
        assert_eq!(ses_archive_extent(&s, &pool, 0).unwrap(), 0);
        check(&s, &pool, id, &w, &t);
        rows.push_back((w, t));
        let (a, b) = &rows[next() as usize % rows.len()];
        let k = ses_archive_get_ram(&s, a[0], a[2]).unwrap();
        assert!(k > 0);
        check(&s, &pool, k, a, b);
    }
    assert_eq!(ses_archive_close(&mut s).unwrap(), 0);
    let inserts = spills + replaced + rows.len() as u64;
    println!(
        "inserts={inserts} spills={spills} replacements={replaced} live={} pool_bytes={}",
        rows.len(),
        pool.len() * 8
    );
}
