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
    #[cfg(target_os = "linux")]
    let rss = std::fs::read_to_string("/proc/self/status")
        .unwrap()
        .lines()
        .find(|line| line.starts_with("VmHWM:"))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse::<u64>()
        .unwrap()
        * 1024;
    #[cfg(not(target_os = "linux"))]
    let rss = 0;
    eprintln!("{insert} {elapsed} {rss}");
    // Exercise every lookup after the timed part, including reuse of
    // removed keys. Recheck linear stops after page and row relocation.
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

    for &id in ids
        .iter()
        .filter(|&&id| id % 17 == 0 && id % 3 != 0)
        .take(16)
    {
        m.observe(id, values(id + 10), None, 0.2).unwrap();
    }
    let mut batch = Vec::new();
    m.lower(0.7, &mut batch).unwrap();
    assert!(batch.is_empty());
    for &id in ids
        .iter()
        .filter(|&&id| id % 17 == 0 && id % 3 != 0)
        .take(16)
    {
        let (_, v) = m
            .begin(
                id,
                exact_motion::Property::Translate,
                exact_motion::Value::ZERO,
                0.7,
            )
            .unwrap()
            .unwrap();
        log.write_all(&v.x.to_bits().to_le_bytes()).unwrap();
    }
    // A chain with every possible split bit, including both ends.
    let mut tree = Motion::new();
    for id in std::iter::once(0)
        .chain((0..64).map(|i| 1u64 << i))
        .chain([u64::MAX])
    {
        assert!(tree.transitions(id, "opacity -exact-spring(180, 12, 1)"));
        tree.observe(id, values(0), None, 0.).unwrap();
    }
    for i in (0..64).rev().step_by(2) {
        tree.remove(1u64 << i);
    }
    for i in (0..64).step_by(2) {
        tree.observe(1u64 << i, [0., 0., 0., 0., 1., 0., 0.], None, 0.)
            .unwrap();
    }
    tree.lower(0., &mut batch).unwrap();
    assert!(!batch.is_empty());
    for x in batch {
        log.write_all(&x.to_bits().to_le_bytes()).unwrap();
    }
}
