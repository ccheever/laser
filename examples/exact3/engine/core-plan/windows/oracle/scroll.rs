use std::cell::Cell;
struct SizeIndex {
    first: usize,
    stop: usize,
    reads: Cell<u32>,
}
impl SizeIndex {
    fn len(&self) -> usize {
        200
    }
    fn total_height(&self) -> f64 {
        1000.
    }
    fn prefix(&self, i: usize) -> Option<f64> {
        assert!(i == self.first || i == self.stop);
        self.reads
            .set(4 * self.reads.get() + if i == self.first { 1 } else { 2 });
        Some(i as f64 * 5.)
    }
}
enum Child {
    Row(usize),
    Space(),
}
struct Mounted {
    child: Child,
}
struct Options {
    estimate: f64,
}
struct List {
    offset: f64,
    lead_mult: [f64; 2],
    mounted: Vec<Mounted>,
    options: Options,
}
include!("lead.rs");

fn main() {
    let mut seed = 0xadec_1248u32;
    let mut pick = |n: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed as u64 * n as u64) >> 32) as usize
    };
    let empty = || List {
        offset: 0.,
        lead_mult: [1., 1.],
        mounted: vec![],
        options: Options { estimate: 5. },
    };
    let mut old = empty();
    let mut next = empty();
    let factors = [0.75, 1., 1.125, 1.5, 1.75, 2., 3.2];
    for i in 0..512 {
        let (first, stop) = [
            (0, 0),
            (0, 100),
            (100, 200),
            (0, 200),
            (0, 80),
            (120, 200),
            (5, 195),
            (30, 31),
        ][i % 8];
        let (first, stop) = (first as usize, stop as usize);
        let index = SizeIndex {
            first,
            stop,
            reads: Cell::new(0),
        };
        next.mounted = (first..stop)
            .map(|j| Mounted {
                child: Child::Row(j),
            })
            .collect();
        next.mounted.push(Mounted {
            child: Child::Space(),
        });
        next.options.estimate = [5., 12.5, 15.][pick(3)];
        next.offset = [
            -1., 0., 5., 60., 99., 100., 125., 150., 175., 200., 350., 650., 710., 825., 880.,
            900., 901.,
        ][pick(17)];
        next.lead_mult = [factors[pick(4)], factors[pick(4)]];
        old.lead_mult = [factors[pick(7)], factors[pick(7)]];
        let step = [1., 50., 75., 100., 120., 245.][pick(6)] * if pick(2) == 0 { -1. } else { 1. };
        let before = next.lead_mult;
        next.appkit_scroll_lead(&index, 100., &old, step);
        println!(
            "{:?}",
            [
                first as u64,
                stop as u64,
                next.offset.to_bits(),
                next.options.estimate.to_bits(),
                step.to_bits(),
                before[0].to_bits(),
                before[1].to_bits(),
                old.lead_mult[0].to_bits(),
                old.lead_mult[1].to_bits(),
                next.lead_mult[0].to_bits(),
                next.lead_mult[1].to_bits(),
                index.reads.get() as u64
            ]
        );
    }
}
