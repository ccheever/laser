use exact_layout::{Budget, LayoutUnit};
use exact_text_balance as rust;
use std::{cell::RefCell, task::Poll};

thread_local! {static LOG: RefCell<Vec<u8>>=RefCell::new(vec![]);}
thread_local! {static JOBS: std::cell::Cell<usize>=const {std::cell::Cell::new(0)};}
fn put(x: u32) {
    LOG.with(|log| log.borrow_mut().extend_from_slice(&x.to_le_bytes()));
}
fn budget(b: &Budget) {
    put(b.remaining);
    put(b.spent);
}
// The two construction-time private assertions need the original fields.
// The instrumented copy differs only in visibility. Polls use the linked crate.
#[allow(dead_code)]
mod inspected {
    include!("../private.rs");
}
impl std::ops::Deref for Balance {
    type Target = inspected::Balance;
    fn deref(&self) -> &Self::Target {
        &self.fields
    }
}
struct Balance {
    job: Box<dyn exact_text::lines::BalanceSearch>,
    fields: inspected::Balance,
}
impl Balance {
    fn new(n: usize, g: &[usize], w: LayoutUnit, m: usize) -> Self {
        JOBS.with(|count| count.set(count.get() + 1));
        put(0);
        put(n as u32);
        put(g.len() as u32);
        put(w.raw() as u32);
        put(m as u32);
        for &v in g {
            put(v as u32);
        }
        Self {
            job: rust::search(n, g, w, m),
            fields: inspected::Balance::new(n, g, w, m),
        }
    }
    fn poll(&mut self, b: &mut Budget, mut f: impl FnMut(usize, usize) -> f64) -> Poll<Vec<usize>> {
        self.drive(b, |i, j, _| Poll::Ready(f(i, j)))
    }
    fn drive(
        &mut self,
        b: &mut Budget,
        mut f: impl FnMut(usize, usize, &mut Budget) -> Poll<f64>,
    ) -> Poll<Vec<usize>> {
        put(1);
        budget(b);
        let r = self.job.poll(b, &mut |i, j, b| {
            put(2);
            put(i as u32);
            put(j as u32);
            budget(b);
            let a = f(i, j, b);
            budget(b);
            if let Poll::Ready(v) = a {
                put(1);
                put(v.to_bits() as u32);
                put((v.to_bits() >> 32) as u32);
            } else {
                put(0);
            }
            a
        });
        put(if r.is_pending() { 3 } else { 4 });
        budget(b);
        if let Poll::Ready(ref ends) = r {
            put(ends.len() as u32);
            for &v in ends {
                put(v as u32);
            }
        }
        r
    }
}
fn select(
    n: usize,
    g: &[usize],
    w: LayoutUnit,
    m: usize,
    f: &mut dyn FnMut(usize, usize) -> f64,
) -> Vec<usize> {
    let mut s = Balance::new(n, g, w, m);
    let Poll::Ready(v) = s.poll(&mut Budget::new(u32::MAX), f) else {
        panic!()
    };
    v
}
include!("../cases.rs");

fn main() {
    tests::run();
    let mut seed = 0xda71c53u32;
    for k in 0..40 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = 5 + (seed % 9) as usize;
        let mut s = Balance::new(n, &[1, n - 1], LayoutUnit::from_raw(448), 2);
        let mut waiting = false;
        for turn in 0..200 {
            let mut b = Budget::new([0, 1, 2, 9][turn % 4]);
            if turn % 3 == 1 {
                b.spent = u32::MAX;
            }
            let result = s.drive(&mut b, |i, j, b| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                if !waiting && seed % 7 == 0 || !b.charge(seed % 2) {
                    waiting = true;
                    return Poll::Pending;
                }
                waiting = false;
                Poll::Ready(match seed % 13 {
                    0 => f64::NAN,
                    1 => f64::INFINITY,
                    2 => 7.015625,
                    3 => 7.015625f64.next_up(),
                    4 => -0.,
                    _ => (j - i) as f64 + (seed % 8) as f64 / 8.,
                })
            });
            if result.is_ready() || (k % 5 == 0 && turn == 1) {
                break;
            }
            assert!(turn < 199);
        }
    }
    let mut s = Balance::new(1, &[], LayoutUnit::ZERO, 0);
    let _ = s.poll(&mut Budget::new(0), |_, _| panic!());
    JOBS.with(|count| {
        std::fs::write("counts.txt", format!("{} search traces", count.get())).unwrap()
    });
    LOG.with(|log| std::fs::write("vectors.bin", &*log.borrow()).unwrap());
}
