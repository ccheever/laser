use contract_lower::anatomy::slot::reach;
use exact_forma::Folding;

fn graph() -> Folding {
    // The package token used by contract/cli/tests/it/anatomy_slot.rs.
    exact_forma::check(
        "forma lib\n\ntheme\n  lib.w = 10px\n",
        &contract_lower::forma_vocab(),
    )
    .unwrap()
}

fn project(f: &Folding, name: &str) -> (Vec<u32>, Vec<u32>, u32, Vec<String>) {
    let mut keys = vec![name.to_string()];
    let mut intern = |s: &str| {
        if let Some(i) = keys.iter().position(|k| k == s) {
            return i as u32;
        }
        keys.push(s.to_string());
        keys.len() as u32 - 1
    };
    let (mut t, mut e) = (vec![], vec![]);
    for token in &f.tokens {
        t.extend([
            intern(&token.name),
            e.len() as u32,
            (token.names.len() + token.bases.len()) as u32,
        ]);
        e.extend(token.names.iter().chain(&token.bases).map(|x| intern(x)));
    }
    (t, e, 0, keys)
}

fn emit(f: &Folding, name: &str) {
    let (t, e, n, keys) = project(f, name);
    let want: Vec<_> = reach(f, name)
        .iter()
        .map(|x| keys.iter().position(|k| k == x).unwrap())
        .collect();
    println!("reach\t{t:?}\t{e:?}\t{n}\t{want:?}");
}

include!("private.rs");
include!("denied.rs");
include!("snapshot.rs");

fn main() {
    let mut f = graph();
    emit(&f, "lib.w");
    let seed = f.tokens[0].clone();
    f.tokens.clear();
    emit(&f, "");
    let mut state = 1139u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state >> 16
    };
    for size in 1..=16 {
        f.tokens.clear();
        for i in 0..size {
            let mut t = seed.clone();
            t.name = i.to_string();
            t.names = (0..next() % 6)
                .map(|_| (next() % (size + 2)).to_string())
                .collect();
            t.bases = vec![format!("space.{}", next() % 3)];
            f.tokens.push(t);
        }
        for start in ["0", "1", "2", "absent"] {
            emit(&f, start);
        }
    }
    f.tokens[1].name = "0".into();
    emit(&f, "0");
    private_cases();
    denied_cases();
    snapshot_cases();
    read_cases();
    provider_cases();
    written_cases();
    parameter_cases();
    ir_cases();
    policy::cases();
    location_cases();
    policy::declaration_cases();
    literal_cases();
    rounds_cases();
    visit_cases();
    policy::class_cases();
    viewport_cases();
    view_cases();
    membership_cases();
    policy::hosts::cases();
    #[cfg(bench_run)]
    bench(&f);
}

#[cfg(bench_run)]
include!("bench.rs");
