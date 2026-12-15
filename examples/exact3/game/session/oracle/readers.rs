use exact_game_core::{Checkpoint, Delivery, Lifetime, Outbound};
use std::io::Write;
use std::rc::Rc;
include!("queue.rs");
pub fn capture(w: &mut impl Write) {
    delivery::record(w);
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
                .map_or((0, u32::MAX), |u| (u.lost, u32::try_from(u.entries.len()).unwrap()));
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
mod delivery {
    use std::{io::Write, rc::Rc};
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Tick(u64);
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Cue {
        key: Key,
    }
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Key {
        tick: Tick,
    }
    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Outbound {
        Cue(Cue),
        Message,
    }
    type Lifetime = u32;
    struct Delivery;
    impl Delivery {
        fn new(_: &u32) -> Self {
            Self
        }
    }
    enum Policy {
        Live,
    }
    const MADE: &str = "made";
    type Checkpoint = Sim;
    #[derive(Clone)]
    struct Sim {
        lifetime: u32,
        confirmed: Rc<std::cell::Cell<u64>>,
        now: u64,
    }
    impl Sim {
        fn lifetime(&self) -> &u32 {
            &self.lifetime
        }
        fn checkpoint(&self) -> Self {
            self.clone()
        }
        fn open(self) -> Self {
            self
        }
        fn tick(&self) -> Tick {
            Tick(self.now)
        }
        fn confirm(&mut self, n: Tick) {
            self.confirmed.set(n.0);
        }
        fn deliver(&mut self, _: &mut Delivery, _: Policy) -> Result<Vec<Outbound>, ()> {
            let cue = |n| {
                Outbound::Cue(Cue {
                    key: Key { tick: Tick(n) },
                })
            };
            Ok(vec![cue(0), Outbound::Message, cue(3), cue(4)])
        }
    }
    include!("delivery.rs");
    pub fn record(w: &mut impl Write) {
        for status in 0..3 {
            for seed in [
                None,
                Some(Seed::Early),
                Some(Seed::SingleSlot),
                Some(Seed::QuietLoad),
                Some(Seed::Retag),
                Some(Seed::Keep(|o| matches!(o, Outbound::Message))),
            ] {
                for now in [0, 5] {
                    let mut q = Deliveries {
                        next: 5,
                        history: 10,
                        seed,
                        simulated: 3,
                        ..Default::default()
                    };
                    if status != 0 {
                        q.delivery = Some((status, Delivery));
                    }
                    let reader = q.reader();
                    q.push(Entry::Out {
                        history: 9,
                        out: Outbound::Message,
                    });
                    let mut sim = Sim {
                        lifetime: 1,
                        now,
                        confirmed: Default::default(),
                    };
                    q.deliver(&mut sim);
                    write!(
                        w,
                        "delivery {status} {now} {} {} {} {} {} {} {} {} {} {} {}",
                        matches!(seed, Some(Seed::Early)),
                        matches!(seed, Some(Seed::SingleSlot)),
                        matches!(seed, Some(Seed::QuietLoad)),
                        matches!(seed, Some(Seed::Retag)),
                        matches!(seed, Some(Seed::Keep(_))),
                        q.next,
                        q.history,
                        sim.confirmed.get(),
                        q.simulated,
                        q.delivery.as_ref().unwrap().0,
                        q.readers[reader.index]
                    )
                    .unwrap();
                    for (n, entry) in q.numbers.iter().zip(&q.held) {
                        match entry {
                            Entry::Out { history, out } => write!(
                                w,
                                " {n} {history} {}",
                                match out {
                                    Outbound::Message => 99,
                                    Outbound::Cue(c) => c.key.tick.0,
                                }
                            )
                            .unwrap(),
                            Entry::Replaced { old, new } => {
                                write!(w, " {n} {new} {}", 100 + old).unwrap()
                            }
                        }
                    }
                    writeln!(w).unwrap();
                }
            }
        }
    }
}
