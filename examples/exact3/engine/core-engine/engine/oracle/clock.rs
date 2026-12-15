#![allow(dead_code)]
use std::cell::Cell;
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
struct Step { scheduled_ms: Option<f64> }
struct Arm { owner: u64 }
struct Firing { arm: Arm, step: Option<Step> }
enum Cause { ClockFired(Firing), Other }
#[derive(PartialEq)]
enum Verdict { Accepted, CommitRefused, Blocked }
struct Turn { cause: Cause, verdict: Verdict }

trait CoreLifecycle {
    fn lifecycle_clock_selected(&self) -> bool;
    fn next_turn_index(&self) -> u64;
    fn lifecycle_turns_from_mut(&mut self, from: u64) -> &mut [Turn];
}
struct Engine {
    selected: bool,
    order: Cell<u32>,
    rows: Vec<Turn>,
}
impl Engine {
    fn note(&self, n: u32) {
        self.order.set(self.order.get() * 8 + n);
    }
}
impl CoreLifecycle for Engine {
    fn lifecycle_clock_selected(&self) -> bool {
        self.note(1);
        self.selected
    }
    fn next_turn_index(&self) -> u64 {
        self.note(2);
        self.rows.len() as u64
    }
    fn lifecycle_turns_from_mut(&mut self, from: u64) -> &mut [Turn] {
        self.note(4);
        assert_eq!(from, 1);
        &mut self.rows[from as usize..]
    }
}
struct Probe<E, P> {
    engine: E,
    publisher: P,
    spent_wakes: BTreeSet<u64>,
}
impl<E: CoreLifecycle, P> Probe<E, P> {
    // PINNED_METHOD
}

fn turn(mode: u32, owner: u64) -> Turn {
    let step = match mode % 4 {
        2 => Some(Step { scheduled_ms: None }),
        3 => Some(Step { scheduled_ms: Some(0.) }),
        _ => None,
    };
    let cause = if mode % 4 == 0 { Cause::Other }
        else { Cause::ClockFired(Firing { arm: Arm { owner }, step }) };
    let verdict = match mode / 4 {
        0 => Verdict::Accepted,
        1 => Verdict::CommitRefused,
        _ => Verdict::Blocked,
    };
    Turn { cause, verdict }
}

fn main() {
    for selected in [false, true] {
        for first in 0..13 {
            for second in 0..13 {
                let mut probe = Probe {
                    engine: Engine { selected, order: Cell::new(0), rows: vec![turn(3, 10)] },
                    publisher: 41,
                    spent_wakes: Default::default(),
                };
                let result = probe.drive(|e, p| {
                    e.note(3);
                    *p += 1;
                    if first < 12 { e.rows.push(turn(first, u64::MAX)); }
                    if second < 12 { e.rows.push(turn(second, 0)); }
                    *p
                });
                assert_eq!(result, 42);
                let keys: Vec<u64> = probe.spent_wakes.into_iter().collect();
                let mut mask = 0;
                for owner in keys {
                    mask |= match owner {
                        u64::MAX => 1,
                        0 => 2,
                        _ => panic!("unexpected spent owner {owner}"),
                    };
                }
                println!("[{},{first},{second},{mask},{}]", u32::from(selected), probe.engine.order.get());
            }
        }
    }
}
