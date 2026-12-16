// Load the pinned modules by path. Test mode exposes the same probes the
// schedules use. Run only record here, the original tests run separately.
#[path = "store/web-host/src/debt.rs"]
mod debt;
#[path = "store/web-host/src/packet.rs"]
mod packet;
#[path = "store/web-host/src/pool.rs"]
mod pool;
use exact_store_api::{Bound, Refusal};
use exact_store_files::{FileInventory, FileLayer, Refusal as Error};
use exact_store_web::Pace;
use std::{cell::RefCell, io::Write, rc::Rc};

fn ledger(log: &mut impl Write) {
    use debt::{Debt, Seed};
    for size in [0, 33 << 20, 430_000_000] {
        for held in [43690, 43691, 54613, 54614, 65535, 65536, 20000, 0] {
            let mut d = Debt::default();
            let mut p = Pace::default();
            for (op, x, y) in [
                (1, size, 0),
                (5, 1, 0),
                (2, size, 0),
                (2, size, 4096),
                (3, size, 43691),
                (4, 0, 0),
                (5, 2, 1),
                (5, 2, 2),
                (5, 0, 0),
                (5, 2, 0),
                (2, size, 4097),
                (5, 1, 0),
                (4, 0, 0),
                (5, 2, 0),
                (2, size, 1),
            ] {
                match op {
                    1 => d.open(p, x),
                    2 => {
                        p.held = held;
                        p.added += if y == 4097 { 65537 } else { 65536 };
                        p.shared += if y == 1 { 131072 } else { 128 };
                        d.charge(p, x, y as usize)
                    }
                    3 => d.refuse(p, x, y),
                    4 => {
                        p.owes = true;
                        d.read(false, p)
                    }
                    _ => {
                        p.maintained += if y == 1 { 7 } else { 8192 };
                        d.pay(
                            p,
                            match x {
                                1 => Some(false),
                                2 => Some(true),
                                _ => None,
                            },
                            match y {
                                1 => Some(&Refusal::Busy),
                                2 => Some(&Refusal::Full),
                                _ => None,
                            },
                        )
                    }
                }
                writeln!(
                    log,
                    "D {op} {} {} {} {} {} {x} {y} {} {} {} {} {} {} {}",
                    p.added,
                    p.shared,
                    p.maintained,
                    p.held,
                    p.owes as u32,
                    d.resting() as u32,
                    d.waited(),
                    d.lent(),
                    d.owed() as u32,
                    d.state(0),
                    d.state(4096),
                    d.state(4097)
                )
                .unwrap();
            }
        }
    }
}

fn packet(log: &mut impl Write, mode: u32, data: &[u8]) {
    let mut v = vec![];
    let mut header = [0; 3];
    let offset = |b: &[u8]| (b.as_ptr() as usize - data.as_ptr() as usize) as u32;
    let r = packet::Packet::new(data);
    let answer = match mode {
        1 => r.keys().map(|keys| {
            header[0] = keys.len() as u32;
            for k in keys {
                v.extend([offset(k), k.len() as u32])
            }
        }),
        2 => r.range(true).map(|range| {
            header = [2, range.limit as u32, range.reverse as u32];
            for b in [range.lo, range.hi] {
                match b {
                    Bound::Unbounded => v.extend([0, 0, 0]),
                    Bound::Included(k) => v.extend([1, offset(k), k.len() as u32]),
                    Bound::Excluded(k) => v.extend([2, offset(k), k.len() as u32]),
                }
            }
        }),
        _ => r.batch().map(|b| {
            let mut pos = 4;
            for (k, val) in b.entries() {
                pos += 8;
                v.extend([
                    pos,
                    k.len() as u32,
                    pos + k.len() as u32,
                    val.map_or(u32::MAX, |x| x.len() as u32),
                ]);
                pos += (k.len() + val.map_or(0, |x| x.len())) as u32;
                header[0] += 1;
            }
        }),
    };
    let status = match answer {
        Ok(()) => 0,
        Err(Refusal::KeyOutOfBounds { bytes }) => {
            header[0] = bytes as u32;
            1
        }
        Err(Refusal::ReservedKey) => 2,
        Err(Refusal::HostFailure(_)) => 7,
        _ => panic!(),
    };
    let hex = data.iter().map(|b| format!("{b:02x}")).collect::<String>();
    write!(log, "P {mode} x{hex} {status}").unwrap();
    for w in header.iter().chain(&v) {
        write!(log, " {w}").unwrap()
    }
    writeln!(log).unwrap();
}
fn packets(log: &mut impl Write) {
    for (mode, b) in [
        (1, vec![2, 0, 0, 0, 1, 0, 0, 0, 7, 2, 0, 0, 0, 8, 9]),
        (2, vec![1, 1, 0, 0, 0, 7, 0, 3, 0, 0, 0]),
        (2, vec![0, 2, 1, 0, 0, 0, 4, 255, 255, 255, 255]),
        (
            3,
            vec![
                2, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 42, 77, 1, 0, 0, 0, 1, 0, 0, 0, 5, 6,
            ],
        ),
        (3, vec![1, 0, 0, 0, 1, 0, 0, 0, 255, 255, 255, 255, 5]),
        (3, vec![1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0]),
        (2, vec![3, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        (1, vec![0; 4]),
        (3, vec![0; 4]),
        (1, vec![255; 4]),
        (3, vec![255; 4]),
    ] {
        for i in 0..=b.len() {
            packet(log, mode, &b[..i])
        }
        let mut tail = b;
        tail.push(9);
        packet(log, mode, &tail);
    }
    let mut key = vec![1, 0, 0, 0, 13, 0, 0, 0, 255, 255, 255, 255];
    key.extend(b"\0exact-store\0");
    packet(log, 3, &key);
}

#[derive(Default)]
struct Disk {
    lengths: [u64; 8],
    events: Vec<(u32, u32, u64, u64)>,
    fail: u32,
}
#[derive(Clone, Default)]
struct Raw(Rc<RefCell<Disk>>);
impl Raw {
    fn effect(&self, op: u32, f: u32, a: u64, n: u64) -> Result<(), Error> {
        let mut d = self.0.borrow_mut();
        d.events.push((op, f, a, n));
        if d.fail == op {
            d.fail = 0;
            return Err(Error::NoSpace);
        }
        let length = &mut d.lengths[f as usize];
        if op == 3 {
            *length = (*length).max(a + n)
        }
        if op == 4 {
            *length = a
        }
        Ok(())
    }
}
impl FileLayer for Raw {
    fn len(&mut self, f: u32) -> Result<u64, Error> {
        self.effect(1, f, 0, 0)?;
        Ok(self.0.borrow().lengths[f as usize])
    }
    fn read(&mut self, f: u32, a: u64, b: &mut [u8]) -> Result<(), Error> {
        self.effect(2, f, a, b.len() as u64)
    }
    fn write(&mut self, f: u32, a: u64, b: &[u8]) -> Result<(), Error> {
        self.effect(3, f, a, b.len() as u64)
    }
    fn truncate(&mut self, f: u32, a: u64) -> Result<(), Error> {
        self.effect(4, f, a, 0)
    }
    fn flush(&mut self, f: u32) -> Result<(), Error> {
        self.effect(5, f, 0, 0)
    }
}
fn pool_trace(log: &mut impl Write) {
    use pool::{Asked, Pool};
    let raw = Raw::default();
    let mut p = Pool::new(raw.clone(), 8192);
    raw.0.borrow_mut().lengths[3] = 1;
    p.scan(2).unwrap();
    raw.0.borrow_mut().events.clear();
    for (op, f, a, n, fail) in [
        (0, 6, 0, 1, 3),
        (0, 6, 0, 1, 0),
        (0, 6, 0, 1, 5),
        (0, 6, 0, 1, 0),
        (0, 7, 0, 1, 0),
        (0, 7, 0, 1, 0),
        (0, 8, 0, 1, 0),
        (3, 6, 4000, 12288, 0),
        (1, 6, 0, 0, 0),
        (3, 6, 20000, 3, 3),
        (1, 6, 0, 0, 0),
        (4, 6, 50, 0, 0),
        (2, 6, 1, 4, 0),
        (5, 6, 0, 0, 0),
        (0, 8, 6, 1, 5),
        (0, 8, 6, 1, 0),
        (0, 8, 0, 1, 0),
    ] {
        raw.0.borrow_mut().fail = fail;
        let result = match op {
            0 => match p.serve(true, &mut Asked(&[a as u32], &[f]), n, |_| Ok(())) {
                Ok(b) => b as u64,
                Err(Refusal::Busy) => 5,
                Err(Refusal::Full) => 7,
                _ => panic!(),
            },
            1 => p.len(f).unwrap(),
            2 => {
                p.read(f, a, &mut vec![0; n]).unwrap();
                0
            }
            3 => {
                if p.write(f, a, &vec![0; n]).is_err() {
                    7
                } else {
                    0
                }
            }
            4 => {
                p.truncate(f, a).unwrap();
                0
            }
            _ => {
                p.flush(f).unwrap();
                0
            }
        };
        write!(log, "F {op} {f} {a} {n} {fail} {result} {}", p.held()).unwrap();
        for (op, file, at, size) in raw.0.borrow_mut().events.drain(..) {
            write!(log, " {op} {file} {at} {size}").unwrap()
        }
        writeln!(log).unwrap();
    }
}
#[test]
fn record() {
    let mut log = std::fs::File::create("trace.out").unwrap();
    ledger(&mut log);
    packets(&mut log);
    pool_trace(&mut log);
}
