use exact_layout::*;
use std::hint::black_box;

fn main() {
    let count = black_box(8192u32);
    let start = std::time::Instant::now();
    let mut checksum = 0u64;
    for _ in 0..8 {
        let arena = FragmentArena::default();
        for index in 0..count {
            let id = arena.insert(Fragment {
                index,
                ..Default::default()
            });
            assert_eq!(id.0, index);
            checksum += u64::from(id.0);
        }
        for index in 0..count {
            arena.release(FragmentId(index));
        }
        let mut q = arena.release_queue();
        let mut spent = 0;
        while !q.is_empty() {
            spent += q.drain(RELEASE_PER_CHARGE);
        }
        assert_eq!(spent, count as usize * 2);
        assert_eq!(arena.fragment_count(), 0);
        checksum += spent as u64;
    }
    let ns = start.elapsed().as_nanos();
    #[cfg(target_os = "linux")]
    {
        // wait4 can include the launcher's pre-exec resident set.
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        let kib = status
            .lines()
            .find(|line| line.starts_with("VmHWM:"))
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap();
        println!("{checksum} {ns} {kib}");
    }
    #[cfg(not(target_os = "linux"))]
    println!("{checksum} {ns}");
}
