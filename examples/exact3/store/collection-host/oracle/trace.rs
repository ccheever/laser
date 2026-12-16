mod stock {
    pub mod queue {
        include!(env!("QUEUE_SOURCE"));
    }
}
mod observed {
    pub use crate::stock::queue::{price, Applied, Kind, Request, Step, Store, LIGHT};
    use std::{fs::OpenOptions, io::Write};
    fn log(line: String) {
        writeln!(
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(std::env::var("TRACE").unwrap())
                .unwrap(),
            "{line}"
        )
        .unwrap();
    }
    pub struct Queue<R>(crate::stock::queue::Queue<R>);
    impl Default for Queue<u32> {
        fn default() -> Self {
            log("new".into());
            Self(Default::default())
        }
    }
    impl Queue<u32> {
        pub fn push(&mut self, r: Request) {
            let b = &r.bytes;
            let n = b.iter().rposition(|&x| x != 0).map_or(0, |i| i + 1);
            log(format!(
                "20 {} {} {} {} {}",
                r.kind as u32,
                r.ticket,
                b.len(),
                n,
                b[..n]
                    .iter()
                    .map(|x| format!("{x:02x}"))
                    .collect::<String>()
            ));
            self.0.push(r)
        }
        pub fn close(&mut self) {
            log("21 1 0 0 0".into());
            self.0.close()
        }
        pub fn end_source(&mut self) {
            log("21 2 0 0 0".into());
            self.0.end_source()
        }
        pub fn settle(&mut self) {
            log("21 0 0 0 0".into());
            self.0.settle()
        }
        pub fn step(&mut self, store: &mut impl Store<Reply = u32>) -> Step<u32> {
            let step = self.0.step(&mut Record(store));
            let (t, k, v) = match step {
                Step::Idle => (0, 0, 0),
                Step::Progress => (1, 0, 0),
                Step::MaintenanceRefused => (2, 0, 0),
                Step::Reply(k, v) => (3, k, v),
            };
            log(format!("{t} {k} {v} 0 0"));
            step
        }
    }
    struct Record<'a, S>(&'a mut S);
    fn checksum(b: &[u8]) -> u32 {
        b.iter()
            .fold(0u32, |h, &v| h.wrapping_mul(31).wrapping_add(v as u32))
    }
    fn service(op: u32, r: Option<bool>) -> Option<bool> {
        log(format!("{op} 0 {} 0 0", r.map_or(0, |x| 1 + x as u32)));
        r
    }
    impl<S: Store<Reply = u32>> Store for Record<'_, S> {
        type Reply = u32;
        fn read(&mut self, b: &[u8]) -> u32 {
            let v = self.0.read(b);
            log(format!("4 {} 0 {v} {}", b.len(), checksum(b)));
            v
        }
        fn barrier(&mut self, b: &[u8]) -> Result<u32, u32> {
            let v = self.0.barrier(b);
            log(format!(
                "5 {} {} {} {}",
                b.len(),
                v.is_err() as u32,
                v.unwrap_or_else(|x| x),
                checksum(b)
            ));
            v
        }
        fn apply(&mut self, b: &[u8], l: bool) -> Applied<u32> {
            let r = self.0.apply(b, l);
            let (tag, v, p) = match r {
                Applied::Busy(v) => (1, v, 0),
                Applied::Deferred => (2, 0, 0),
                Applied::Answer { reply, packet } => (
                    if packet.is_some() { 3 } else { 0 },
                    reply,
                    packet.unwrap_or(0),
                ),
            };
            log(format!(
                "{} {} {tag} {v} {} {p}",
                if l { 7 } else { 6 },
                b.len(),
                checksum(b)
            ));
            r
        }
        fn debt(&self, n: usize) -> u32 {
            let v = self.0.debt(n);
            log(format!("8 {n} {v} 0 0"));
            v
        }
        fn maintain(&mut self) -> Option<bool> {
            service(9, self.0.maintain())
        }
        fn reclaim(&mut self) -> Option<bool> {
            service(10, self.0.reclaim())
        }
    }
}
include!(env!("QUEUE_CASES"));

struct Random(std::cell::Cell<u32>);
impl Random {
    fn next(&self) -> u32 {
        let v = self.0.get().wrapping_mul(1664525).wrapping_add(1013904223);
        self.0.set(v);
        v >> 8
    }
    fn service(&self) -> Option<bool> {
        match self.next() % 3 {
            0 => None,
            1 => Some(false),
            _ => Some(true),
        }
    }
}
impl Store for Random {
    type Reply = u32;
    fn read(&mut self, _: &[u8]) -> u32 {
        self.next()
    }
    fn debt(&self, _: usize) -> u32 {
        self.next() % 3
    }
    fn barrier(&mut self, _: &[u8]) -> Result<u32, u32> {
        if self.next() % 3 == 0 {
            Ok(self.next())
        } else {
            Err(self.next())
        }
    }
    fn apply(&mut self, b: &[u8], l: bool) -> Applied<u32> {
        match self.next() % 5 {
            0 if l => Applied::Deferred,
            1 | 2 => Applied::Busy(self.next()),
            x => Applied::Answer {
                reply: self.next(),
                packet: (x != 3).then_some(b.len() + 5),
            },
        }
    }
    fn maintain(&mut self) -> Option<bool> {
        self.service()
    }
    fn reclaim(&mut self) -> Option<bool> {
        self.service()
    }
}
#[test]
fn seeded() {
    let mut store = Random(std::cell::Cell::new(0x39047));
    for _ in 0..6 {
        let mut q = Queue::default();
        for ticket in 0..70 {
            match store.next() % 9 {
                0 => q.settle(),
                1..=4 => q.push(Request {
                    ticket,
                    kind: match store.next() % 6 {
                        0 => Kind::Barrier,
                        1 => Kind::Read,
                        _ => Kind::Apply,
                    },
                    bytes: (0..store.next() % 26).map(|_| store.next() as u8).collect(),
                }),
                _ => {}
            }
            q.step(&mut store);
        }
    }
}

// After a Busy write, spend the eight-read allowance, pay for its
// retry and query the debt again. Only debt 1 renews the allowance.
#[test]
fn zz_paid_retry() {
    struct Retry {
        busy: bool,
        debt: u32,
        after: u32,
    }
    impl Store for Retry {
        type Reply = u32;
        fn read(&mut self, _: &[u8]) -> u32 {
            99
        }
        fn debt(&self, _: usize) -> u32 {
            self.debt
        }
        fn barrier(&mut self, _: &[u8]) -> Result<u32, u32> {
            unreachable!()
        }
        fn apply(&mut self, _: &[u8], light: bool) -> Applied<u32> {
            assert!(!light);
            if self.busy {
                self.busy = false;
                self.debt = 1;
                return Applied::Busy(0);
            }
            Applied::Answer {
                reply: 42,
                packet: None,
            }
        }
        fn maintain(&mut self) -> Option<bool> {
            self.debt = self.after;
            Some(false)
        }
        fn reclaim(&mut self) -> Option<bool> {
            None
        }
    }
    for after in [0, 1, 2, u32::MAX] {
        let mut store = Retry {
            busy: true,
            debt: 0,
            after,
        };
        let mut q = Queue::default();
        q.push(Request {
            kind: Kind::Apply,
            ticket: 42,
            bytes: vec![],
        });
        assert!(matches!(q.step(&mut store), Step::Progress));
        store.debt = 0;
        for ticket in 1..=9 {
            q.push(Request {
                kind: Kind::Read,
                ticket,
                bytes: vec![],
            });
        }
        for ticket in 1..=8 {
            assert!(matches!(q.step(&mut store),Step::Reply(t,99) if t==ticket));
        }
        assert!(matches!(q.step(&mut store), Step::Progress));
        store.debt = 0;
        let next = q.step(&mut store);
        if after == 1 {
            assert!(matches!(next, Step::Reply(9, 99)));
        } else {
            assert!(matches!(next, Step::Reply(42, 42)));
        }
    }
}

// Same packet and debt on either side of close. The closed queue must
// short-circuit before even asking for the packet debt.
#[test]
fn zzz_controls() {
    struct Packets;
    impl Store for Packets {
        type Reply = u32;
        fn read(&mut self, _: &[u8]) -> u32 {
            99
        }
        fn debt(&self, n: usize) -> u32 {
            u32::from(n != LIGHT)
        }
        fn barrier(&mut self, _: &[u8]) -> Result<u32, u32> {
            Ok(7)
        }
        fn apply(&mut self, _: &[u8], _: bool) -> Applied<u32> {
            Applied::Answer {
                reply: 680,
                packet: Some(64),
            }
        }
        fn maintain(&mut self) -> Option<bool> {
            Some(false)
        }
        fn reclaim(&mut self) -> Option<bool> {
            None
        }
    }
    for closed in [false, true] {
        let mut q = Queue::default();
        q.push(Request {
            kind: Kind::Apply,
            ticket: 40,
            bytes: vec![42],
        });
        if closed {
            q.settle();
            q.close();
            assert_eq!(q.step(&mut Packets), Step::Reply(40, 680));
            assert_eq!(q.step(&mut Packets), Step::Idle);
        } else {
            assert_eq!(q.step(&mut Packets), Step::Progress);
            assert_eq!(q.step(&mut Packets), Step::Progress);
        }
        for kind in [Kind::Read, Kind::Apply, Kind::Barrier] {
            q.push(Request {
                kind,
                ticket: 41,
                bytes: vec![1],
            });
        }
        q.end_source();
        assert_eq!(q.step(&mut Packets), Step::Reply(41, 7));
        q.close();
        assert_eq!(q.step(&mut Packets), Step::Idle);
    }
}
