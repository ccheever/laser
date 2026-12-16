// The Rust body and the adapter are both included from the measured sources.
use contract::Termination;
use contract_lower::{Bound, Site, termination::Check};
use exact_plan::{Plan, RegionKind};
use std::{hint::black_box, path::Path, time::Instant};

#[allow(dead_code)]
mod fixtures {
    include!("cases.rs");
    pub fn all() -> Vec<String> {
        programs()
    }
}

mod reference {
    use super::*;
    include!("summary.rs");
    pub fn run(plan: &Plan, check: &Check<'_>) -> Termination {
        summarize(plan, check)
    }
}

mod adapted {
    use super::*;
    use crate as cli_k;
    include!("columns.rs");
    include!("adapted_summary.rs");
    pub fn run(plan: &Plan, check: &Check<'_>) -> Termination {
        summarize(plan, check)
    }
    pub fn storage(plan: &Plan, check: &Check<'_>) -> usize {
        let (f, s, r, m) = columns(plan, check);
        f.capacity() + 8 * (s.capacity() + r.capacity()) + 4 * m.capacity()
    }
}

#[path = "abi/termination.rs"]
mod termination;

fn fields(t: &Termination) -> [u64; 7] {
    [
        t.list_sites as u64,
        t.list_loops as u64,
        t.render_loops as u64,
        t.max_list_steps,
        t.max_render_rows,
        t.declared_maxima as u64,
        t.warnings.len() as u64,
    ]
}

fn main() {
    let path = Path::new("joined-fixture/app.contract");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let plans: Vec<_> = fixtures::all()
        .iter()
        .map(|source| {
            std::fs::write(path, source).unwrap();
            contract::compile_path(path).unwrap()
        })
        .collect();
    assert_eq!(plans.len(), 22);
    let checks: Vec<_> = plans.iter().map(Check::new).collect();
    let inputs = || plans.iter().zip(&checks);
    let mut capacity = 0;
    for (plan, check) in inputs() {
        let a = reference::run(plan, check);
        let b = adapted::run(plan, check);
        assert_eq!(fields(&a), fields(&b));
        assert!(a.coverage.rows().eq(b.coverage.rows()));
        assert!(a.warnings.is_empty());
        capacity = capacity.max(adapted::storage(plan, check));
    }
    eprintln!("peak column capacity {capacity} bytes");
    eprintln!("report size {} bytes", size_of::<Termination>());
    let time = |laser| {
        let start = Instant::now();
        for _ in 0..1000 {
            for (plan, check) in inputs() {
                let (p, c) = black_box((plan, check));
                let result = if laser {
                    adapted::run(p, c)
                } else {
                    reference::run(p, c)
                };
                black_box(result);
            }
        }
        start.elapsed().as_nanos()
    };
    time(true);
    time(false);
    println!("termination_22,rust_ns,k_ns,control_ns");
    for i in 0..21 {
        let a = time(i % 2 == 1);
        let b = time(i % 2 == 0);
        let (rust, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        println!("{i},{rust},{k},{}", time(false));
    }
}
