use crate::work::{self, Parts, Work};
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn execute<T>(task: impl Future<Output = T>) -> (usize, T) {
    let mut task = pin!(task);
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(result) = task.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            return (polls, result);
        }
    }
}

fn save(data: &mut Vec<u8>, ns: &[usize]) {
    for &n in ns {
        data.extend(u32::try_from(n).unwrap().to_le_bytes());
    }
}

fn credit(w: &mut Work) -> usize {
    let mut left = 1;
    while !w.due() {
        left += 1;
    }
    256 - left
}

fn list<const N: usize>(data: &mut Vec<u8>, n: usize, pop: usize, steps: usize, discard: bool) {
    let mut p = Parts::<[u32; N]>::default();
    for i in 0..n {
        p.push([i as u32; N]);
    }
    let mut removed = vec![];
    for _ in 0..pop {
        removed.push(p.pop().map_or(u32::MAX, |x| x[0]));
    }
    if let Some(last) = p.last_mut() {
        last[0] = u32::MAX;
    }
    if p.len() > 1 {
        p.get_mut(1)[0] = 0xabcd;
    }
    let last = p.last().map_or(-1i64, |x| x[0] as i64);
    let rows: Vec<_> = p.iter().map(|v| v[0]).collect();
    let mut w = Work::default();
    w.can_wait_for_shaping = true;
    assert!(!w.due_chunk(steps));
    let polls = if discard {
        execute(p.discard(&mut w)).0
    } else {
        let (polls, values) = execute(p.gather(&mut w));
        assert!(values.iter().map(|v| v[0]).eq(rows.iter().copied()));
        polls
    };
    save(
        data,
        &[
            n,
            pop,
            steps,
            discard as usize,
            4 * N,
            polls,
            credit(&mut w),
            rows.len(),
        ],
    );
    data.extend(last.to_le_bytes());
    for id in removed.into_iter().chain(rows) {
        data.extend(id.to_le_bytes());
    }
}

pub fn harvest() {
    let mut data = vec![];
    let mut count = 0;
    for n in [0, 1, 2, 255, 256, 257, 511, 512, 513, 769] {
        for pop in [0, 1, 2] {
            for discard in [false, true] {
                list::<1>(&mut data, n, pop, 255, discard);
                list::<9>(&mut data, n, pop, 253, discard);
                count += 2;
            }
        }
    }
    std::fs::write("parts.bin", data).unwrap();
    println!("parts {count}");

    let mut data = vec![];
    let mut count = 0;
    for n in [0, 1, 255, 256, 257, 512, 513] {
        for mode in 0..5 {
            let v: Vec<_> = (0..n as u32).collect();
            let mut w = Work::default();
            w.can_wait_for_shaping = true;
            assert!(!w.due_chunk(255));
            let mut output = vec![99u32; 3];
            let (polls, rows) = match mode {
                0 => execute(work::copied(&mut w, &v)),
                1 => execute(work::filled(&mut w, 47, n)),
                2 => execute(work::collect(&mut w, v.iter().copied())),
                3 => (execute(work::extend(&mut w, &mut output, &v)).0, output),
                _ => (
                    execute(work::grow(&mut w, &mut output, 47, n + 3)).0,
                    output,
                ),
            };
            save(&mut data, &[n, mode, polls, credit(&mut w), rows.len()]);
            for id in rows {
                data.extend(id.to_le_bytes());
            }
            count += 1;
        }
    }
    std::fs::write("tables.bin", data).unwrap();
    println!("tables {count}");
}

pub fn retirements() {
    use std::{cell::Cell, rc::Rc};
    struct Count(Rc<Cell<usize>>);
    impl Drop for Count {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }
    let mut data = Vec::new();
    let mut cases = 0;
    for size in [0, 1, 255, 256, 257, 1793, 2047, 2048, 2049, 8192, 65536] {
        for pops in [0, 1, 2] {
            let dropped = Rc::new(Cell::new(0));
            let mut p = Parts::default();
            for _ in 0..size {
                p.push(Count(dropped.clone()));
            }
            for _ in 0..pops {
                drop(p.pop());
            }
            dropped.set(0);
            let arena = exact_layout::FragmentArena::default();
            let mut queue = arena.release_queue();
            p.retire(&arena);
            save(
                &mut data,
                &[size, pops, dropped.get(), queue.is_empty() as usize],
            );
            for limit in [0, 1, 2, 0, 7, 245, 1, 1, 256] {
                let used = queue.drain(limit);
                save(
                    &mut data,
                    &[limit, used, dropped.get(), queue.is_empty() as usize],
                );
            }
            assert!(queue.is_empty());
            assert_eq!(dropped.get(), size.saturating_sub(pops));
            cases += 1;
        }
    }
    std::fs::write("retirements.bin", data).unwrap();
    println!("retirements {cases}");
}
