use super::*;
use exact_layout::{DeterministicShaper, TextStyle};
use exact_text::{
    items::Items,
    lines::{BalancePolicy, BalanceSearch, BalancedLines, Prepared, Settings},
};

#[derive(Default)]
struct Observer {
    calls: Vec<(usize, usize, u32, u32)>,
    waiting: Option<(usize, usize)>,
    completed: usize,
}

impl Observer {
    fn poll(
        &mut self,
        job: &mut dyn BalanceSearch,
        budget: &mut Budget,
        seed: usize,
    ) -> Poll<Vec<usize>> {
        self.calls.clear();
        job.poll(budget, &mut |i, j, budget| {
            self.calls.push((i, j, budget.spent, budget.remaining));
            if let Some(pair) = self.waiting {
                assert_eq!(pair, (i, j));
            } else if (self.completed + seed) % 7 == 0 {
                self.waiting = Some((i, j));
                return Poll::Pending;
            }
            if !budget.charge((self.completed % 3 == 1) as u32) {
                self.waiting = Some((i, j));
                return Poll::Pending;
            }
            self.waiting = None;
            self.completed += 1;
            let key = seed.wrapping_add(i * 37 + j * 61);
            Poll::Ready(match key % 23 {
                0 => f64::INFINITY,
                1 => f64::NAN,
                2 => f64::NEG_INFINITY,
                3 => f64::MAX,
                4 => -0.,
                5 => 7.015625,
                6 => f64::from_bits(7.015625f64.to_bits() + 1),
                _ => (j - i) as f64 + (key % 63) as f64 / 64.,
            })
        })
    }
}

fn compare(n: usize, greedy: &[usize], limit: usize, seed: usize) {
    let offer = LayoutUnit::from_raw(7 * 64);
    let mut candidate = Balance::new(n, greedy, offer, limit);
    let mut original = rust_balance::Balance::new(n, greedy, offer, limit);
    let (mut a, mut b) = (Observer::default(), Observer::default());
    for step in 0..100_000 {
        let mut x = Budget::new([0, 1, 2, 0, 3, 8, u32::MAX][step % 7]);
        if step % 3 == 1 {
            x.spent = u32::MAX - 1;
        }
        let mut y = x;
        let got = a.poll(&mut candidate, &mut x, seed);
        let expected = b.poll(&mut original, &mut y, seed);
        assert_eq!(a.calls, b.calls, "seed {seed} at poll {step}");
        assert_eq!((x, &got), (y, &expected));
        if got.is_ready() {
            assert_eq!(candidate.poll(&mut Budget::new(0), |_, _| panic!()), got);
            return;
        }
    }
    panic!("did not finish seed {seed}");
}

#[test]
fn equal_polls_charges_retries_and_results() {
    compare(1, &[], 0, 0);
    compare(1, &[0], 1, 0);
    compare(5, &[0, 1, 2, 3, 4], 5, 0);
    for seed in 0..512 {
        let n = 2 + seed * 193 % 96;
        let lines = 1 + seed % (n - 1).min(7);
        let greedy: Vec<_> = (1..=lines).map(|k| k * (n - 1) / lines).collect();
        compare(n, &greedy, lines + seed % 3 - 1, seed);
    }
    for n in [32, 33, 34, 255, 256, 257, 258, 513] {
        compare(n, &[1, n - 1], 2, n);
    }
}

#[test]
fn ties_fit_allowance_and_no_finite_path() {
    let greedy = [3, 4];
    for measured in [
        0.,
        7.015625,
        f64::from_bits(7.015625f64.to_bits() + 1),
        f64::INFINITY,
        f64::NAN,
        f64::MAX,
    ] {
        let offer = LayoutUnit::from_raw(7 * 64);
        let f = |_: usize, _: usize| measured;
        let expected = rust_balance::select(5, &greedy, offer, 2, &mut f.clone());
        assert_eq!(select(5, &greedy, offer, 2, &mut f.clone()), expected);
        if measured <= 7.015625 {
            assert_eq!(expected, [1, 4]);
        } else {
            assert_eq!(expected, greedy);
        }
    }
}

#[test]
fn reject_malformed_pages_and_parent_chains() {
    use laser_balance::*;
    let mut pairs = [u64::MAX; 4];
    for (c, p, credit) in [(1, 2, 3), (3, 0, 1), (0, 0, 0), (0, 0, 257)] {
        assert!(!balance_plan(&[0.], 3, c, p, credit, &mut pairs).unwrap().ok);
    }
    let mut costs = [f64::INFINITY; 3];
    let mut parents = [u32::MAX; 3];
    for q in [1, 3 << 32, u64::MAX] {
        assert_eq!(
            u32::MAX,
            balance_score(
                &[0.],
                5.,
                exact_layout_unit::FIT_ALLOWANCE,
                &[q],
                &[1.],
                &mut costs,
                &mut parents
            )
            .unwrap()
        );
    }
    assert_eq!(
        u32::MAX,
        balance_score(
            &[0.],
            5.,
            exact_layout_unit::FIT_ALLOWANCE,
            &[0],
            &[],
            &mut costs,
            &mut parents
        )
        .unwrap()
    );
    assert!(!balance_trace(&[0, 0, 0], 2, &mut [0; 2]).unwrap());
    assert!(!balance_trace(&[0, 1, 0, 1], 2, &mut [0; 2]).unwrap());
    assert!(!balance_trace(&[0, 0, 0, 2], 2, &mut [0; 2]).unwrap());
    assert!(!representable(131072, 65536));
    assert_eq!(representable(131071, 65535), usize::BITS > 32);
}

#[test]
fn paragraphs_and_scheduled_layout_agree() {
    let mut shaper = DeterministicShaper { em: 10. };
    for s in [
        "one two three four five six",
        "ab\tcd e  f gh i j ",
        "a\u{ad}bcd ef g\u{ad}h ij",
        "123 45\n6 78 9",
        "日 ab אב cd ef gh 🌅 ij kl mn",
        "x",
        "",
    ] {
        for width in [20, 46, 84] {
            let p = Prepared::new(
                &Items::plain(s),
                &[TextStyle::default()],
                Settings {
                    width: LayoutUnit::from_raw(width * 64),
                    indent: LayoutUnit::from_raw(64),
                    ..Default::default()
                },
                &mut shaper,
            )
            .unwrap();
            for max_lines in [1, 6, 32] {
                let a = BalancePolicy {
                    select: search,
                    max_lines,
                };
                let b = BalancePolicy {
                    select: rust_balance::search,
                    max_lines,
                };
                let expected = p.balanced(&mut shaper, b);
                assert_eq!(p.balanced(&mut shaper, a), expected);
                let (mut x, mut y) = (BalancedLines::default(), BalancedLines::default());
                let mut index = 0;
                for step in 0..10000 {
                    let mut bx = Budget::new([0, 1, 3, 7][step % 4]);
                    let mut by = bx;
                    let got = x.next(&p, &mut shaper, a, &mut bx);
                    let reference = y.next(&p, &mut shaper, b, &mut by);
                    assert_eq!((bx, &got), (by, &reference));
                    if let Poll::Ready(line) = got {
                        let Some(line) = line else {
                            assert_eq!(index, expected.len());
                            break;
                        };
                        assert_eq!(line, expected[index]);
                        index += 1;
                    }
                    assert!(step < 9999);
                }
            }
        }
    }
}

#[test]
fn cancel_or_resume_at_every_reply() {
    let offer = LayoutUnit::from_raw(256 * 64);
    let greedy = [50, 100];
    // The seed row issues exactly 99 measurements. The next row
    // starts with 170 credits, enough to fill this entire page.
    assert!(PAGE <= 170);
    for position in 99..=99 + PAGE {
        for cancel in [true, false] {
            let mut job = Balance::new(101, &greedy, offer, 2);
            let mut calls = 0;
            let mut pair = None;
            let mut charge = Budget::new(256);
            let result = BalanceSearch::poll(&mut job, &mut charge, &mut |i, j, b| {
                if calls == position {
                    assert!(b.charge(1));
                    pair = Some((i, j));
                    Poll::Pending
                } else {
                    calls += 1;
                    Poll::Ready((j - i) as f64)
                }
            });
            assert!(result.is_pending());
            assert_eq!(job.parked.as_ref().unwrap().ready, (position - 99) % PAGE);
            assert_eq!(calls, position);
            assert!(pair.is_some());
            if cancel {
                drop(job);
                assert_eq!(calls, position);
                continue;
            }
            let result = job.poll(&mut Budget::new(u32::MAX), |i, j| {
                if let Some(last) = pair.take() {
                    assert_eq!((i, j), last);
                }
                (j - i) as f64
            });
            assert!(pair.is_none());
            assert_eq!(result, Poll::Ready(greedy.to_vec()));
        }
    }
}

#[test]
fn wide_table_dispatches_without_materializing_all_rows() {
    // 2^16 rows of 2^16 cells exceed the table loan. Run a paid
    // prefix and discard the job before allocating subsequent rows.
    let greedy: Vec<usize> = (1..=65536).map(|i| 2 * i - 1).collect();
    let mut wide = Balance::new(131072, &greedy, LayoutUnit::ZERO, 65536);
    let mut original = rust_balance::Balance::new(131072, &greedy, LayoutUnit::ZERO, 65536);
    assert!(wide.wide.is_some());
    assert!(wide.parents.is_empty());
    let mut a = Vec::new();
    let mut b = Vec::new();
    let mut x = Budget::new(1);
    let mut y = x;
    let got = wide.poll(&mut x, |i, j| {
        a.push((i, j));
        0.
    });
    let expected = original.poll(&mut y, |i, j| {
        b.push((i, j));
        0.
    });
    assert!(got.is_pending());
    assert!(!a.is_empty());
    assert_eq!((got, x, a), (expected, y, b));
}

#[test]
fn arithmetic_skips_pay_for_missing_cells_and_zero_costs_keep_earliest_parent() {
    // A nonfinite row can stay empty all the way through the table.
    for lines in [1, 2, 5, 17, 26] {
        let greedy: Vec<_> = (1..=lines).map(|i| i * 92 / lines).collect();
        for used in [0., f64::INFINITY] {
            for credit in [0, 1, 2, 3, 9] {
                let mut x = Balance::new(93, &greedy, LayoutUnit::ZERO, lines);
                let mut y = rust_balance::Balance::new(93, &greedy, LayoutUnit::ZERO, lines);
                let mut more = credit;
                loop {
                    let mut a = Budget::new(more);
                    let mut b = a;
                    let mut p = Vec::new();
                    let mut q = Vec::new();
                    let k = x.poll(&mut a, |i, j| {
                        p.push((i, j));
                        used
                    });
                    let r = y.poll(&mut b, |i, j| {
                        q.push((i, j));
                        used
                    });
                    assert_eq!((&k, a, p), (&r, b, q));
                    if k.is_ready() {
                        break;
                    }
                    more = more.max(1);
                }
                assert!(x.parked.is_none());
            }
        }
    }
}

#[test]
fn caught_measurement_panic_retries_the_unanswered_pair() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let mut job = Balance::new(101, &[50, 100], LayoutUnit::from_raw(256 * 64), 2);
    let mut calls = 0;
    let mut pending = None;
    let mut b = Budget::new(256);
    let result = catch_unwind(AssertUnwindSafe(|| {
        job.poll(&mut b, |i, j| {
            if calls == 116 {
                pending = Some((i, j));
                panic!("interrupted measurement");
            }
            calls += 1;
            (j - i) as f64
        })
    }));
    assert!(result.is_err() && pending.is_some());
    let resumed = job.poll(&mut b, |i, j| {
        if let Some(pair) = pending.take() {
            assert_eq!((i, j), pair);
        }
        calls += 1;
        (j - i) as f64
    });
    assert!(pending.is_none());
    assert_eq!(resumed, Poll::Ready(vec![50, 100]));
    assert_eq!(calls, 99 + 99 * 100 / 2);
    assert_eq!(b.spent, (2 * 99 * 100 / 2 + 255) / 256);
}

#[test]
fn fit_boundaries_use_the_layout_unit_rule() {
    for raw in [i32::MIN, -65, -1, 0, 1, 63, 64, 65, 10000, i32::MAX] {
        let offer = LayoutUnit::from_raw(raw);
        let edge = offer.to_f64() + exact_layout_unit::FIT_ALLOWANCE;
        for measured in [edge.next_down(), edge, edge.next_up()] {
            let expected = rust_balance::select(5, &[3, 4], offer, 2, &mut |_, _| measured);
            assert_eq!(select(5, &[3, 4], offer, 2, &mut |_, _| measured), expected);
            if exact_layout_unit::fits(measured, offer.to_f64()) {
                assert_eq!(expected, [1, 4]);
            } else {
                assert_eq!(expected, [3, 4]);
            }
        }
    }
}
