// The same unsorted inputs and complete outputs for both implementations.
use std::io::{self, Write};
use std::time::Instant;
use web::Motion;
fn main() {
    let n = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut ids: Vec<u64> = (0..n as u64).collect();
    let mut seed = 0x5eed84a2u64;
    for i in (1..n).rev() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        ids.swap(i, (seed % (i as u64 + 1)) as usize);
    }
    let mut m = Motion::new();
    let mut out = Vec::new();
    let values = |id: u64| [id as f64, 0., 0., 0., 1., 0., 1.];
    let start = Instant::now();
    for &id in &ids {
        assert!(m.transitions(id, "translate 100ms"));
        m.observe(id, values(id), None, 0.).unwrap();
    }
    let insert = start.elapsed().as_nanos();
    for &id in &ids {
        m.observe(id, values(id), None, 0.1).unwrap();
    }
    m.lower(0.1, &mut out).unwrap();
    let elapsed = start.elapsed().as_nanos();
    eprintln!("{insert} {elapsed}");
    // Exercise every lookup after the timed part, including reuse of
    // removed keys. Keep a linear curve active across row relocation.
    let mut log = io::BufWriter::new(io::stdout().lock());
    for x in out {
        log.write_all(&x.to_bits().to_le_bytes()).unwrap();
    }
    for &id in &ids {
        if id % 17 == 0 {
            assert!(m.transitions(id, "translate 1s linear(0, .3 50%, 1)"));
        }
        m.set_visible(id, false);
    }
    for &id in &ids {
        assert!(!m.is_visible(id));
        if id % 3 == 0 {
            m.remove(id);
        }
    }
    for id in 0..n as u64 {
        assert_eq!(m.is_visible(id), id % 3 == 0);
        if id % 3 == 0 {
            m.set_visible(id, false);
        }
        assert!(!m.is_visible(id));
        log.write_all(&[m.is_visible(id) as u8]).unwrap();
    }
}
