#[allow(dead_code)]
mod reference;
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("PAGES_ABI"));
}
use std::{hint::black_box, time::Instant};

fn rust(n: u32) -> u64 {
    let mut m = reference::Index::new();
    for i in 0..n {
        assert!(m.insert_if_absent(i, i).is_none());
    }
    (0..n).map(|i| *m.get(&i).unwrap().1 as u64).sum()
}
fn laser(n: u32) -> u64 {
    let mut p = vec![0; (4 + 72 * (4 + n / 14)) as usize];
    let h = k::gc_paged_map_new(&mut p).unwrap();
    for i in 0..n {
        let r = k::gc_pages_edit(&mut p, h, 0, i as u64, i).unwrap();
        assert_eq!(r.status, 0);
    }
    let mut path = [0; 40];
    let mut sum = 0;
    for i in 0..n {
        let r = k::gc_pages_find(&p, h, i as u64, &mut path, 0).unwrap();
        assert_eq!(r.kind, 1);
        sum += r.slot as u64;
    }
    assert!(k::gc_pages_release(&mut p, h).unwrap());
    assert_eq!(p[0], p[2]);
    sum
}

fn main() {
    let name = std::env::args().nth(1).unwrap();
    let f = if name == "rust" { rust } else { laser };
    let n = 65536;
    for _ in 0..2 {
        let start = Instant::now();
        let sum = f(black_box(n));
        assert_eq!(sum, (n as u64) * (n as u64 - 1) / 2);
        println!("{}", start.elapsed().as_nanos());
    }

    // VmHWM describes this executable, excluding the launcher before exec.
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        let line = status
            .lines()
            .find(|line| line.starts_with("VmHWM:"))
            .unwrap();
        println!("{}", line.split_whitespace().nth(1).unwrap());
    }
}
