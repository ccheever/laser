// The methods under test come directly from carried.rs. Only the process
// effect is synchronous here. Drive the inbox explicitly to fix interleavings.
use std::collections::BTreeMap;
use std::process::Command;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
type Ticket = u64;
type HostWake = Arc<dyn Fn() + Send + Sync>;
type Starts = Box<dyn Fn() -> Command + Send>;
type ModuleAsk = Box<dyn FnMut(Asked) + Send>;
struct Asked {
    key: u64,
    source: String,
    args: Vec<u8>,
}
struct Answer {
    key: u64,
    reply: Reply,
}
enum Heard {
    Answered(Answer),
    WriteFailed(String),
    Ended(String),
}
enum Reply {
    Called(Result<Vec<u8>, CallFailure>),
}
enum CallFailureKind {
    Unavailable,
}
struct CallFailure {
    kind: CallFailureKind,
    message: String,
}
struct Carrier;
impl Carrier {
    fn start(c: Command, _: impl Fn(Heard) + 'static) -> Result<Self, String> {
        if c.get_program() == "fail" {
            Err("spawn".into())
        } else {
            Ok(Self)
        }
    }
    fn ask(&mut self, _: &Asked) {}
    fn interrupt(&mut self) {}
    fn end(self) -> String {
        "exit status: 17".into()
    }
}
struct Call<C> {
    capability: C,
    source: String,
    args: Vec<u8>,
}
struct CapabilityInfo {
    ticket: u64,
}
include!("body.rs");

fn trace(ops: &[(u8, u64)]) {
    let mut c = CarrierChannel::new(Box::new(|| Command::new("ok")));
    println!("#");
    for &(op, key) in ops {
        let r = &mut c.carried;
        let gen = r.generation;
        let mut ids = Vec::new();
        let mut action = 0;
        match op {
            0 | 8 => {
                r.starts = Ok(Box::new(move || {
                    Command::new(if op == 8 { "fail" } else { "ok" })
                }));
                let before = r.sent.len();
                let result = r.ask(
                    key,
                    CapabilityInfo { ticket: key },
                    format!("s{key}"),
                    vec![],
                );
                if !result.is_empty() {
                    action = 2;
                } else if r.sent.len() > before {
                    action = 1;
                }
            }
            1 => {
                action = r.sent.contains_key(&key) as i32;
                c.cancel(key);
            }
            2 | 3 | 4 | 5 => {
                let epoch = if op == 5 { gen.wrapping_sub(1) } else { gen };
                let event = match op {
                    3 => Heard::WriteFailed("write".into()),
                    4 => Heard::Ended("end".into()),
                    _ => Heard::Answered(Answer {
                        key,
                        reply: Reply::Called(Ok(vec![42])),
                    }),
                };
                let n = r.inbox.lock().notices.len();
                r.inbox.put(epoch, event);
                action = (r.inbox.lock().notices.len() > n) as i32;
            }
            6 => {
                let heard = r.inbox.next(Duration::ZERO);
                if let Some(h) = heard {
                    action = match &h {
                        Heard::Answered(_) => 1,
                        Heard::WriteFailed(_) => 2,
                        Heard::Ended(_) => {
                            if r.write_failure.is_some() {
                                7
                            } else {
                                5
                            }
                        }
                    };
                    for (cap, reply) in r.heard(h) {
                        match reply {
                            Reply::Called(Ok(data)) => assert_eq!(data, [42]),
                            Reply::Called(Err(f)) => {
                                let reason = if action == 7 { "write" } else { "end" };
                                assert_eq!(f.message,format!("s{}: the carrier ended ({reason}; exit status: 17); the next call starts another",cap.ticket));
                            }
                        }
                        ids.push(cap.ticket);
                    }
                }
            }
            7 => c.retire(),
            9 => {
                for _ in 0..key {
                    for k in [1, 999] {
                        r.inbox.put(
                            gen,
                            Heard::Answered(Answer {
                                key: k,
                                reply: Reply::Called(Ok(vec![42])),
                            }),
                        );
                    }
                }
            }
            _ => unreachable!(),
        }
        let r = &c.carried;
        let w = r.inbox.lock();
        print!(
            "{op} {key} {action} {} {} {} {} {}",
            r.sent.len(),
            w.notices.len(),
            r.generation,
            w.ended as u8,
            w.serial
        );
        for id in ids {
            print!(" {id}");
        }
        println!();
    }
}
fn main() {
    trace(&[(0, 1), (1, 1), (0, 2), (2, 1), (2, 2), (6, 0), (6, 0)]);
    trace(&[
        (8, 0),
        (0, 0),
        (0, u64::MAX),
        (0, 1 << 63),
        (0, 1),
        (0, 1),
        (3, 0),
        (2, 1),
        (4, 0),
        (2, 0),
        (6, 0),
        (6, 0),
        (6, 0),
        (0, 1),
        (5, 1),
        (7, 0),
        (0, 1),
        (2, 1),
        (6, 0),
    ]);
    trace(&[
        (0, 1),
        (0, 2),
        (0, 3),
        (2, 1),
        (2, 2),
        (2, 3),
        (1, 2),
        (1, 1),
        (1, 3),
        (4, 0),
        (6, 0),
    ]);
    for n in [2, 16, 128] {
        let mut ops: Vec<_> = (1..=n).map(|k| (0, k)).collect();
        ops.extend([(1, 1), (0, n + 1), (4, 0), (6, 0)]);
        trace(&ops);
    }
    for n in [2, 16] {
        let mut ops: Vec<_> = (1..=n).map(|k| (0, k)).collect();
        ops.extend([(9, 10000), (4, 0), (6, 0), (6, 0)]);
        trace(&ops);
    }
    let mut seed = 0xc011ab1eu64;
    for _ in 0..8 {
        let mut ops = vec![(0, 0)];
        for _ in 0..96 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let op = [0, 0, 0, 0, 1, 2, 2, 2, 3, 4, 5, 6, 6, 6, 6, 7][(seed >> 60) as usize];
            let key = if seed & 8 == 0 { seed } else { seed & 7 };
            ops.push((op, key));
        }
        trace(&ops);
    }
    // Exhaust every crit-bit level, including the final branch at bit zero.
    for depth in [63, 64] {
        let mut ops: Vec<_> = (0..depth).map(|bit| (0, 1u64 << bit)).collect();
        ops.extend([(0, 0), (2, 0), (2, 0), (6, 0), (4, 0), (6, 0)]);
        trace(&ops);
    }
    // Cross 255 for both resident counts, then for a single loss delivery.
    let mut wide: Vec<_> = (1..=300).map(|key| (0, key)).collect();
    wide.extend((1..=300).rev().map(|key| (2, key)));
    wide.extend([(6, 0), (7, 0)]);
    trace(&wide);
    let mut loss: Vec<_> = (1..=300).rev().map(|key| (0, key)).collect();
    loss.extend([(4, 0), (6, 0)]);
    trace(&loss);
}
