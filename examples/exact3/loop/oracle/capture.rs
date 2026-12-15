// Appended to the private module in a disposable copy. The reference bodies
// retain all original expressions including the debug-only visit amplifier.
include!("pack.rs");

fn record(row: serde_json::Value) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var_os("LOOP_LOG").unwrap())
        .unwrap();
    let mut line = serde_json::to_vec(&(std::thread::current().name(), row)).unwrap();
    line.push(b'\n');
    file.write_all(&line).unwrap();
}

pub(super) fn next_counted(
    jobs: &[Job], pending: &[usize], active: &[usize], extra: bool, mut visit: impl FnMut() -> bool,
) -> Option<usize> {
    let mut probes = 0u64;
    let selected = stock_next_counted(jobs, pending, active, extra, || {
        probes += 1;
        visit()
    });
    let packet = Packet::jobs(jobs);
    record(serde_json::json!([
        "scan", packet.words, packet.names, packet.text, ids(pending), ids(active),
        extra, probes, selected.map(index).unwrap_or(u32::MAX)
    ]));
    selected
}

#[test]
fn loop_boundaries() {
    let mut rng = 0xe7ac73u64;
    let mut draw = |n: u64| {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((rng >> 32) % n) as usize
    };
    let names = ["checkout", "checkout2", "checkou", "browser", "simulator", "early-target", "é", "x", "y", ""];
    for run in 0..96 {
        let mut jobs = vec![Job::default(); 1 + draw(6)];
        for j in &mut jobs {
            j.quiet = draw(12) == 1;
            j.publishes = draw(3) == 1;
            j.seconds = draw(5) as f64;
            for _ in 0..draw(4) {
                j.exclusive.push(names[draw(names.len() as u64)].into());
            }
            for _ in 0..draw(3) {
                j.reads.push(names[draw(names.len() as u64)].into());
            }
            j.simulator_slots = draw(4);
            j.pools = Pools { simulator: draw(4), browser: draw(4), early_target: draw(4) };
        }
        let split = draw(jobs.len() as u64 + 1);
        let pending: Vec<_> = (split..jobs.len()).rev().collect();
        let active: Vec<_> = (0..split).collect();
        next_counted(&jobs, &pending, &active, run % 7 == 0, || true);
    }
}
