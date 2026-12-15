use contract_lower::{Bound, Input, SiteBound};

fn cases() -> Vec<SiteBound> {
    let mut bounds = Vec::new();
    for file in [
        "contract/cli/tests/fixtures/termination/literal-over-bound.contract",
        "diag/fixtures/lower-termination-bound/input/app.contract",
        "diag/fixtures/lower-termination-bound/within/app.contract",
    ] {
        let source = std::fs::read_to_string(file).unwrap();
        let file = contract_syntax::parse(&source).unwrap();
        let checked = contract_types::check(&file, contract_lower::tags::style).unwrap();
        let analysis = contract_analyze::check(&checked).unwrap();
        let plan = contract_lower::lower(&checked, &analysis, None).unwrap();
        bounds.extend(contract_lower::termination_bounds(&plan));
    }
    let mut seed = 1254u64;
    let mut row = bounds[0].clone();
    for value in [0, 65535, 65536, 65537, u64::MAX]
        .into_iter()
        .chain((0..32).map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            seed >> 47
        }))
    {
        row.steps = Bound::AtMost(value);
        bounds.push(row.clone());
    }
    row.steps = Bound::FromInput(Input::PlanValue);
    bounds.push(row);
    bounds
}

fn pair(b: &SiteBound) -> (u32, u64) {
    match b.steps {
        Bound::AtMost(n) => (0, n),
        Bound::FromInput(_) => (1, 0),
        Bound::FromInputs(_) => (2, 0),
    }
}
#[cfg(not(bench))]
pub fn limits() {
    for b in cases() {
        let (tag, n) = pair(&b);
        println!("{tag} {n} {}", b.holds_for_all_admitted_values());
    }
}

#[cfg(bench)]
fn main() {
    use std::{hint::black_box, time::Instant};
    mod abi {
        include!(concat!(env!("K_ABI"), "/term.rs"));
    }
    let rows = cases();
    for i in 0..9 {
        let mut results = [(0, 0); 2];
        for j in [i % 2, 1 - i % 2] {
            let start = Instant::now();
            let mut total = 0;
            for _ in 0..20000 {
                for b in &rows {
                    let b = black_box(b);
                    total += if j == 0 {
                        b.holds_for_all_admitted_values()
                    } else {
                        let (tag, n) = pair(b);
                        abi::cl_termination_site_bound_holds_for_all_admitted_values(tag, n)
                            .unwrap()
                    } as usize;
                }
            }
            results[j] = (total, start.elapsed().as_nanos());
        }
        assert_eq!(results[0].0, results[1].0);
        println!("{} {} {}", results[0].0, results[0].1, results[1].1);
    }
}
