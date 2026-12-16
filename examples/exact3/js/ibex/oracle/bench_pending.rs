// Compare the private pending table with opaque handles of the same type.
// No VM, JSON conversion, scheduling or JS calls enter any timing.
use std::{collections::BTreeMap, hint::black_box, num::NonZeroUsize as Shape, time::Instant};
mod k {
    include!(env!("K_ABI"));
}
include!("bench_common.rs");

#[derive(Default)]
struct Host {
    ids: [u64; 2],
    rows: Vec<k::IbxPending>,
    pending: Vec<Option<Shape>>,
    response: Option<String>,
}
include!("adapter/local.rs");

trait Table: Default {
    fn push(&mut self, shape: Shape) -> u64;
    fn take(&mut self, id: u64) -> Shape;
}
impl Table for Host {
    fn push(&mut self, shape: Shape) -> u64 {
        self.issue(shape).unwrap()
    }
    fn take(&mut self, id: u64) -> Shape {
        self.consume(id).unwrap()
    }
}

#[derive(Default)]
struct Tree(u64, BTreeMap<u64, Shape>);
impl Table for Tree {
    fn push(&mut self, shape: Shape) -> u64 {
        self.0 += 1;
        self.1.insert(self.0, shape);
        self.0
    }
    fn take(&mut self, id: u64) -> Shape {
        self.1.remove(&id).unwrap()
    }
}

#[derive(Default)]
struct Linear {
    ids: [u64; 2],
    rows: Vec<(u64, u32)>,
    pending: Vec<Option<Shape>>,
}
impl Table for Linear {
    fn push(&mut self, shape: Shape) -> u64 {
        self.ids[0] += 1;
        let key = self.ids[0];
        let mut vacant = None;
        for (slot, &(id, live)) in self.rows.iter().enumerate() {
            if live == 0 {
                vacant.get_or_insert(slot);
            } else if id == key {
                self.pending[slot] = Some(shape);
                return key;
            }
        }
        if let Some(i) = vacant {
            self.rows[i] = (key, 1);
            self.pending[i] = Some(shape);
        } else {
            self.rows.push((key, 1));
            self.pending.push(Some(shape));
        }
        self.ids[1] += 1;
        key
    }
    fn take(&mut self, id: u64) -> Shape {
        let i = self.rows.iter().position(|&r| r == (id, 1)).unwrap();
        self.rows[i] = (0, 0);
        self.ids[1] -= 1;
        self.pending[i].take().unwrap()
    }
}

fn fill<T: Table>(n: usize) -> T {
    let mut t = T::default();
    for i in 1..=n {
        black_box(t.push(Shape::new(i).unwrap()));
    }
    t
}

fn cycle<T: Table>(n: usize) -> usize {
    let mut t = fill::<T>(n);
    let mut sum = 0;
    for i in (1..=n).rev() {
        let value = black_box(t.take(black_box(i as u64)));
        sum += value.get() * i;
    }
    sum
}
fn check<T: Table>(n: usize) {
    let mut t = T::default();
    for i in 1..=2 * n {
        assert_eq!(t.push(Shape::new(i).unwrap()), i as u64);
        if i % n == 0 {
            for j in (i - n + 1..=i).rev() {
                assert_eq!(t.take(j as u64).get(), j);
            }
        }
    }
    assert_eq!(cycle::<T>(n), (1..=n).map(|i| i * i).sum::<usize>());
}

fn main() {
    #[cfg(measure_heap)]
    print!("retained_heap_bytes");
    #[cfg(not(measure_heap))]
    println!("workload,tree_ns,linear_ns,adapter_ns,tree_repeat_ns");
    for n in [1, 16, 128] {
        check::<Tree>(n);
        check::<Linear>(n);
        check::<Host>(n);
        #[cfg(measure_heap)]
        print!(
            " n{n}(tree,linear,adapter)={},{},{}",
            heap::retained(|| fill::<Tree>(n)),
            heap::retained(|| fill::<Linear>(n)),
            heap::retained(|| fill::<Host>(n))
        );
        #[cfg(not(measure_heap))]
        for r in 0..23 {
            let mut times = [0; 4];
            for j in 0..4 {
                let slot = if r % 2 == 0 { j } else { 3 - j };
                let rounds = 16384 / n;
                times[slot] = match slot {
                    1 => batch(rounds, || cycle::<Linear>(black_box(n))),
                    2 => batch(rounds, || cycle::<Host>(black_box(n))),
                    _ => batch(rounds, || cycle::<Tree>(black_box(n))),
                };
            }
            if r >= 2 {
                println!(
                    "pending{n},{},{},{},{}",
                    times[0], times[1], times[2], times[3]
                );
            }
        }
    }
    #[cfg(measure_heap)]
    println!();
}
