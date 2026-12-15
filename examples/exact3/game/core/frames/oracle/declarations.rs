use exact_game_core::data::OrderedMap;
type RowKey = u32;
type Erased = u32;
#[derive(Default)]
struct Resolved {
    born: u64,
}
#[derive(Default)]
struct Declarations(Option<Box<OrderedMap<RowKey, usize>>>);
#[derive(Default)]
struct Run {
    rows: Vec<(RowKey, Erased, Resolved)>,
    used: usize,
    same: bool,
    declared: usize,
    declaration_seed: u8,
    index: Declarations,
    declaration_steps: u64,
    index_builds: usize,
}
impl Run {
    // DECLARE

    fn write(&mut self, key: u32, value: u32) {
        let used = self.used;
        let at = self.declare(key, || 0);
        if self.declaration_seed != 3 || at >= used {
            self.rows[at].1 = value;
        }
    }
}

fn main() {
    for seed in [0, 3] {
        let mut run = Run {
            declaration_seed: seed,
            ..Run::default()
        };
        for (round, n) in SIZES.into_iter().enumerate() {
            run.used = 0;
            run.index = Declarations::default();
            for i in (0..n).map(|i| (i + round as u32) % n) {
                run.write(i, i);
            }
            for i in (0..n).rev() {
                run.write(i, i + 10);
            }
            let mut rows = Vec::new();
            for &(key, value, _) in &run.rows[..run.used] {
                rows.extend([key, value]);
            }
            println!(
                "round {seed} {round} {n} {} {rows:?}",
                run.index.0.is_some()
            );
        }
    }
    for n in [1000, 8000] {
        let mut run = Run::default();
        for i in 0..n {
            run.write(i, i);
        }
        run.used = 0;
        run.index = Declarations::default();
        run.declaration_steps = 0;
        for i in 0..n {
            run.write(i, i + 1);
        }
        println!("work {n} {}", run.declaration_steps <= u64::from(n) * 32);
    }
}
