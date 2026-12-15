use exact_game_core::{Checkpoint, Delivery, Lifetime, Outbound};
use std::io::Write;
use std::rc::Rc;
include!("queue.rs");
pub fn capture(w: &mut impl Write) {
    for (next, first, a, b) in [
        (0, 0, 0, 0),
        (1, 0, 0, 1),
        (64, 0, 0, 64),
        (65, 0, 0, 1),
        (69, 4, 0, 66),
        (70, 7, 68, 69),
        (u32::MAX as u64 + 100, 4, 8, 9),
    ] {
        let mut q = Deliveries::default();
        let r = q.reader();
        let t = q.reader();
        let foreign = Deliveries::default().reader();
        q.readers = vec![a, b];
        q.first = first;
        q.next = next;
        let nums = [0, 0, 1, 2, 4, 5, 5, 7, 18, 63, 64, 65, 66, 67, 68, 68, 69];
        q.numbers = nums
            .iter()
            .copied()
            .filter(|&n| n >= first && n < next)
            .collect();
        q.held = q
            .numbers
            .iter()
            .map(|&n| Entry::Replaced { old: n, new: n + 1 })
            .collect();
        write!(w, "queue {next} {first} {a} {b}").unwrap();
        q.trim();
        write!(w, " {} {}", q.first, q.held.len()).unwrap();
        for reader in [&r, &t, &foreign] {
            let (lost, n) = q
                .unread(reader)
                .map_or((0, u32::MAX), |u| (u.lost, u.entries.len() as u32));
            write!(w, " {lost} {n}").unwrap();
        }
        q.read(&r);
        write!(w, " {} {} {}", q.readers[0], q.first, q.held.len()).unwrap();
        for n in nums.iter().copied().filter(|&n| n >= first && n < next) {
            write!(w, " {n}").unwrap();
        }
        writeln!(w).unwrap();
    }
    let mut reader = PublicationReader::default();
    for (op, a, b) in [
        (0, 0, 0),
        (1, 0, 0),
        (2, 0, 0),
        (4, 30, 9),
        (4, 30, 9),
        (4, 35, 2),
        (4, 4294967298, 8),
        (3, 0, 0),
        (4, 4294967400, 13),
        (5, 0, 0),
    ] {
        match op {
            0 => reader.work.accept(),
            1 => reader.work.lookup(),
            2 => reader.work.callback(),
            3 => reader.work.new_lifetime(),
            4 => reader.work.observe(&Looks([a, b])),
            _ => reader.work.seed_visual_scan(),
        }
        write!(w, "work {op} {a} {b}").unwrap();
        for n in reader.work() {
            write!(w, " {n}").unwrap();
        }
        writeln!(w).unwrap();
    }
}
struct Looks([u64; 2]);
impl Looks {
    fn publication_name_work(&self) -> [u64; 2] {
        self.0
    }
}
#[derive(Default)]
struct Names;
impl Names {
    fn work(&self) -> [u64; 2] {
        [11, 19]
    }
}
#[derive(Default)]
struct PublicationReader {
    work: work::Work,
    names: Names,
}
mod work {
    include!("counts.rs");
}
