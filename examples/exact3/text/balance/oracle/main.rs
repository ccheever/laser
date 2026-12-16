#![allow(unexpected_cfgs)]
mod k {
    include!(concat!(env!("K_ABI"), "/balance.rs"));
}
fn fit() {
    let mut checks = 0;
    for raw in [i32::MIN, -65, -1, 0, 1, 63, 64, 65, 192, i32::MAX] {
        let width = exact_layout_unit::LayoutUnit::from_raw(raw).to_f64();
        let edge = width + exact_layout_unit::FIT_ALLOWANCE;
        for used in [
            edge.next_down(),
            edge,
            edge.next_up(),
            f64::NAN,
            f64::INFINITY,
        ] {
            assert_eq!(
                k::balance_fits(used, width).unwrap(),
                exact_layout_unit::fits(used, width)
            );
            checks += 1;
        }
    }
    let edges = [
        -0.0,
        0.0,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -f64::from_bits(1),
    ];
    for offer in edges {
        for used in edges {
            assert_eq!(
                k::balance_fits(used, offer).unwrap(),
                exact_layout_unit::fits(used, offer)
            );
            checks += 1;
        }
    }
    println!("{checks} fit checks passed");
}

use exact_layout::{Budget, LayoutUnit};
use exact_text_balance as reference;
use std::{hint::black_box, task::Poll, time::Instant};

#[derive(Default)]
struct Observer {
    wait: Option<(usize, usize)>,
    done: usize,
    trace: Vec<(usize, usize, u32, u32)>,
}
impl Observer {
    fn call(&mut self, i: usize, j: usize, b: &mut Budget, seed: usize) -> Poll<f64> {
        self.trace.push((i, j, b.spent, b.remaining));
        if let Some(pair) = self.wait {
            assert_eq!(pair, (i, j));
        } else if (self.done + seed) % 7 == 0 {
            self.wait = Some((i, j));
            return Poll::Pending;
        }
        if !b.charge((self.done % 3 == 1) as u32) {
            self.wait = Some((i, j));
            return Poll::Pending;
        }
        self.wait = None;
        self.done += 1;
        let key = seed + i * 37 + j * 61;
        Poll::Ready(match key % 23 {
            0 => f64::INFINITY,
            1 => f64::NAN,
            2 => f64::NEG_INFINITY,
            3 => f64::MAX,
            4 => -0.,
            5 => 7.015625,
            6 => 7.015625f64.next_up(),
            7 => f64::from_bits(1),
            8 => -f64::from_bits(1),
            _ => (j - i) as f64 + (key % 63) as f64 / 64.,
        })
    }
}

fn trace(n: usize, g: &[usize], limit: usize, seed: usize, cancel: Option<usize>) -> usize {
    let mut original = reference::search(n, g, LayoutUnit::from_raw(448), limit);
    let greedy = g.iter().map(|&v| v as u32).collect::<Vec<_>>();
    let mut words = vec![0; g.len() * (n - g.len() + 1)];
    let mut costs = vec![0.; 2 * (n - g.len())];
    let mut ends = vec![u32::MAX; g.len()];
    let mut job =
        k::balance_search(n as u32, &greedy, 448, limit as u32, &mut words, &mut costs).unwrap();
    let (mut a, mut b) = (Observer::default(), Observer::default());
    for step in 0..100000 {
        let mut x = Budget::new([0, 1, 2, 0, 3, 8, u32::MAX][step % 7]);
        if step % 3 == 1 {
            x.spent = u32::MAX - 1;
        }
        let mut y = x;
        a.trace.clear();
        b.trace.clear();
        let expected = original.poll(&mut x, &mut |i, j, budget| a.call(i, j, budget, seed));
        let mut answer = None;
        let got = loop {
            job = k::balance_step(
                &job,
                y.remaining,
                y.spent,
                answer.is_some(),
                answer.unwrap_or(0.),
                &mut words,
                &mut costs,
                &mut ends,
            )
            .unwrap();
            y.spent = job.spent;
            y.remaining = job.remaining;
            match job.status {
                0 => break Poll::Ready(ends.iter().map(|&v| v as usize).collect::<Vec<_>>()),
                1 => break Poll::Pending,
                2 => match b.call(job.start as usize, job.end as usize, &mut y, seed) {
                    Poll::Pending => break Poll::Pending,
                    Poll::Ready(v) => answer = Some(v),
                },
                _ => panic!("{job:?}"),
            }
        };
        assert_eq!(a.trace, b.trace, "seed {seed}, poll {step}");
        assert_eq!((x, &expected), (y, &got));
        if got.is_ready() {
            let saved = ends.clone();
            ends.fill(u32::MAX);
            let again =
                k::balance_step(&job, 0, 0, false, 0., &mut words, &mut costs, &mut ends).unwrap();
            assert_eq!((again.status, ends), (0, saved));
            return step + 1;
        }
        assert!(ends.iter().all(|&v| v == u32::MAX));
        if cancel == Some(step) {
            return step + 1;
        }
    }
    panic!("stalled")
}

fn select(w: &[f64], greedy: &[usize], raw: i32, table: bool) {
    let n = if table { 5 } else { w.len() };
    let expected = reference::select(n, greedy, LayoutUnit::from_raw(raw), 6, &mut |i, j| {
        if table {
            w[i * n + j]
        } else {
            w[j] - w[i]
        }
    });
    let g: Vec<_> = greedy.iter().map(|&i| i as u32).collect();
    let mut ends = vec![0; g.len()];
    let status = k::balance_select(
        n as u32,
        &g,
        raw,
        6,
        w,
        table,
        &mut vec![0; (n + 1) * g.len()],
        &mut vec![0.; 2 * n],
        &mut ends,
    )
    .unwrap();
    assert_eq!(status, 0);
    assert!(expected
        .iter()
        .copied()
        .eq(ends.iter().map(|&v| v as usize)));
}

fn capacity() {
    let mut words = [0; 8];
    let mut costs = [0.; 6];
    let mut ends = [77; 2];
    let init = k::balance_new(5, &[3, 4], 192, 2, &mut [0; 1], &mut costs).unwrap();
    let step = k::balance_step(&init, 1, 0, false, 0., &mut [7; 8], &mut costs, &mut ends).unwrap();
    assert_eq!((init.status, step.status, ends), (5, 5, [77; 2]));
    let g = [3, 4];
    for (count, greedy, status) in [
        (0, &g[..], 3),
        (5, &[3, 5], 3),
        (u32::MAX, &[1, u32::MAX - 1], 6),
        (2_000_000_000, &[1, 2, 1_999_999_999], 6),
    ] {
        let bad = k::balance_new(count, greedy, 192, 3, &mut words, &mut costs).unwrap();
        assert_eq!(bad.status, status);
        assert_eq!(
            k::balance_step(&bad, 1, 0, false, 0., &mut words, &mut costs, &mut ends)
                .unwrap()
                .status,
            status
        );
    }
    let short = k::balance_new(5, &g, 192, 2, &mut words, &mut costs[..5]).unwrap();
    assert_eq!(short.status, 5);
    assert_eq!(
        k::balance_step(&short, 1, 0, false, 0., &mut words, &mut costs, &mut ends)
            .unwrap()
            .status,
        5
    );
    let fresh = k::balance_new(5, &g, 192, 2, &mut words, &mut costs).unwrap();
    for (nw, nc, ne) in [(1, 6, 2), (8, 5, 2), (8, 6, 1)] {
        let short = k::balance_step(
            &fresh,
            1,
            0,
            false,
            0.,
            &mut words[..nw],
            &mut costs[..nc],
            &mut ends[..ne],
        )
        .unwrap();
        assert_eq!((short.status, ends), (4, [77; 2]));
    }
    for table in [false, true] {
        let job = k::balance_new(5, &g, 192, 2, &mut words, &mut costs).unwrap();
        let short =
            k::balance_poll(&job, 1, 0, &[0.], table, &mut words, &mut costs, &mut ends).unwrap();
        assert_eq!((short.status, ends), (4, [77; 2]));
        let retry = k::balance_poll(
            &short,
            0,
            short.spent,
            &[0.; 25],
            table,
            &mut words,
            &mut costs,
            &mut ends,
        )
        .unwrap();
        assert_eq!((retry.status, ends), (0, [1, 4]));
        ends.fill(77);
    }
    for g in [&[4, 4][..], &[4, 3], &[3], &[]] {
        assert_eq!(
            k::balance_new(5, g, 0, 2, &mut words, &mut costs)
                .unwrap()
                .status,
            3
        );
    }
    let job = k::balance_new(5, &[3, 4], 0, 2, &mut words, &mut costs).unwrap();
    let job = k::balance_poll(
        &job,
        1,
        0,
        &[0.; 5],
        false,
        &mut words[..4],
        &mut costs,
        &mut ends,
    )
    .unwrap();
    assert_eq!((job.status, ends), (4, [77; 2]));
    let job = k::balance_poll(
        &job, 0, job.spent, &[0.; 5], false, &mut words, &mut costs, &mut ends,
    )
    .unwrap();
    assert_eq!((job.status, ends), (0, [1, 4]));
}

#[cfg(meter)]
mod memory;
fn bench() {
    let widths: Vec<_> = (0..65).map(|i| i as f64).collect();
    let run = |laser| {
        let now = Instant::now();
        for _ in 0..500 {
            let w = black_box(&widths);
            if laser {
                let mut words = vec![0; 189];
                let mut costs = vec![0.; 124];
                let mut ends = vec![0; 3];
                assert_eq!(
                    k::balance_select(
                        65,
                        &[22, 44, 64],
                        1408,
                        6,
                        w,
                        false,
                        &mut words,
                        &mut costs,
                        &mut ends
                    )
                    .unwrap(),
                    0
                );
                assert_eq!(black_box(ends), [21, 42, 64]);
            } else {
                let ends = reference::select(
                    65,
                    &[22, 44, 64],
                    LayoutUnit::from_raw(1408),
                    6,
                    &mut |i, j| w[j] - w[i],
                );
                assert_eq!(black_box(ends), [21, 42, 64]);
            }
        }
        now.elapsed().as_micros()
    };
    #[cfg(meter)]
    {
        for on in [false, true] {
            let peak = memory::peak(|| {
                run(on);
            });
            println!("K={on} peak {peak}");
        }
        return;
    }
    for on in [true, false] {
        run(on);
    }
    for i in 0..7 {
        let (r, l) = if i % 2 == 0 {
            (run(false), run(true))
        } else {
            let k = run(true);
            (run(false), k)
        };
        println!("us {r} {l} {}", run(false));
    }
}
fn main() {
    fit();
    let mut selections = 0;
    let mut wide = 0;
    let mut schedules = 0;
    let mut choose = |w: &[f64], g: &[usize], raw, table| {
        select(w, g, raw, table);
        selections += 1;
    };
    let mut schedule = |n, g: &[usize], limit, seed, cancel| {
        schedules += 1;
        trace(n, g, limit, seed, cancel)
    };
    let mut table = [0.; 25];
    table[2] = 3.;
    table[14] = 3.;
    choose(&table, &[3, 4], 192, true);
    let high = 1usize << 32;
    for n in [high, high + 1] {
        let expected = reference::select(n, &[n - 1], LayoutUnit::ZERO, 0, &mut |_, _| panic!());
        let mut ends = [0];
        assert_eq!(
            k::balance_wide(n as u64, &[(n - 1) as u64], 0, &mut ends).unwrap(),
            0
        );
        assert_eq!(ends[0] as usize, expected[0]);
        wide += 1;
    }
    for (g, limit, capacity, status) in [
        (&[][..], 0, 1, 3),
        (&[1 << 32, 1 << 32], 0, 1, 3),
        (&[1], 0, 1, 3),
        (&[1 << 32], 1, 1, 6),
        (&[1 << 32], 0, 0, 5),
    ] {
        assert_eq!(
            k::balance_wide((1u64 << 32) + 1, g, limit, &mut [0][..capacity]).unwrap(),
            status
        );
    }
    capacity();
    choose(&[0., 1.5, 3.01, 4.51, 6.01, 6.51], &[2, 4, 5], 192, false);
    choose(&[0., 1., 2., 3., 4., 6., 7.], &[3, 5, 6], 192, false);
    choose(
        &(0..101).map(|x| x as f64).collect::<Vec<_>>(),
        &[50, 100],
        3200,
        false,
    );
    for raw in [i32::MIN, -65, -1, 0, 1, 63, 64, 65, 10000, i32::MAX] {
        let edge = LayoutUnit::from_raw(raw).to_f64() + 0.015625;
        for value in [
            edge.next_down(),
            edge,
            edge.next_up(),
            0.,
            -0.,
            f64::NEG_INFINITY,
            f64::from_bits(1),
            -f64::from_bits(1),
            f64::INFINITY,
            f64::NAN,
            f64::MAX,
        ] {
            choose(&[value; 25], &[3, 4], raw, true);
            choose(&[0., value, 2., 3., 4.], &[3, 4], raw, false);
        }
    }
    let mut polls = schedule(1, &[], 0, 0, None)
        + schedule(1, &[0], 1, 0, None)
        + schedule(5, &[0, 1, 2, 3, 4], 5, 0, None);
    let mut state = 0xc001d00du32;
    for seed in 0..512 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = 2 + (state as usize) % 96;
        let lines = 1 + seed % (n - 1).min(7);
        let g = (1..=lines).map(|k| k * (n - 1) / lines).collect::<Vec<_>>();
        polls += schedule(n, &g, lines + seed % 3 - 1, seed, None);
    }
    for n in [32, 33, 34, 255, 256, 257, 258, 513] {
        polls += schedule(n, &[1, n - 1], 2, n, None);
    }
    for at in 0..32 {
        polls += schedule(101, &[50, 100], 2, 8, Some(at));
    }
    println!("{selections} selections and {wide} wide skips, {schedules} poll schedules, {polls} polls, invalid and capacity retry passed");
    if std::env::args().any(|s| s == "bench") {
        bench();
    }
}
