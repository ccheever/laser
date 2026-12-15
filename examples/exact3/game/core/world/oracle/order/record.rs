
// Observe a complete tick, including the order, both input words and every write.
struct CountTrace {
    carried: bool,
    hash: u64,
    rows: u32,
}

impl CountTrace {
    fn new(carried: bool) -> Self {
        Self { carried, hash: 0xcbf29ce484222325, rows: 0 }
    }
    fn row(&mut self, step: u32, before: u32, after: u32) {
        self.rows += 1;
        for word in [step, before, after] {
            self.hash = (self.hash ^ word as u64).wrapping_mul(0x100000001b3);
        }
    }
}

thread_local! {
    static TRACES: std::cell::RefCell<Vec<CountTrace>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn observe(a: &Sim, b: &Sim, script: &Script, seed: u64, keep: bool) -> bool {
    use std::io::Write;
    let found = first_order_dependence(a, b, script);
    let observations = TRACES.with(|log| std::mem::take(&mut *log.borrow_mut()));
    // The unmodified Twins control has no Summing callback.
    if let Some(first) = observations.first() {
        let mut initial = Vec::new();
        for (entity, (step, count)) in a.world().query::<(&twins::Step, &Count)>().iter() {
            for word in [entity.index, step.0, count.0] {
                initial.extend_from_slice(&word.to_le_bytes());
            }
        }
        let n = initial.len() / 12;
        let path = format!("rows_{n}.bin");
        if let Ok(existing) = std::fs::read(&path) {
            assert_eq!(existing, initial);
        } else {
            std::fs::write(&path, initial).unwrap();
        }
        let mut log = std::fs::OpenOptions::new().create(true).append(true)
            .open("order.txt").unwrap();
        let mismatch = found.as_ref().map_or(0, |d| d.tick.0 + 1);
        write!(log, "{seed} {n} {} {} {} {mismatch}", first.carried as u32,
               keep as u32, script.ticks).unwrap();
        for tick in observations {
            assert_eq!(tick.rows as usize, n);
            write!(log, " {}", tick.hash).unwrap();
        }
        writeln!(log).unwrap();
    }
    found.is_some()
}

fn small_order<const C: bool>(layout: Layout, seed: u64, keep: bool) {
    let mut a = Sim::new::<Summing<C>>(layout, 5, Identity::default()).unwrap();
    let b = a.permuted(seed);
    if keep {
        inject(&a, Some(Fault::DenseKeepsOrder));
        inject(&b, Some(Fault::DenseKeepsOrder));
    }
    let script = Script { events: vec![], ticks: 4 };
    observe(&a, &b, &script, seed, keep);
}

#[test]
fn order_boundaries() {
    for (n, seed) in [(0, 0), (1, u64::MAX), (2, 5), (7, 99), (15, 13), (33, 4711123),
                      (66, 0xefe81576431), (513, 12345678)] {
        let layout = Layout::of(n, false, false);
        small_order::<true>(layout, seed, false);
        small_order::<false>(layout, seed, false);
        small_order::<true>(layout, seed, true);
    }
}
