fn observe(available: [Available; 2], env: EnvRevision) -> ConstraintSpace {
    let v = ConstraintSpace::root(available, env);
    let pair = |a| match a {
        Available::Definite(u) => (0, u.raw()),
        Available::MinContent => (1, 0),
        Available::MaxContent => (2, 0),
    };
    let (a, x) = pair(available[0]);
    let (b, y) = pair(available[1]);
    let [first, second] = v.percent_basis;
    println!("ROOT {a} {x} {b} {y} {} {} {} {} {}", v.env.0, first.is_some(), first.unwrap_or_default().raw(), second.is_some(), second.unwrap_or_default().raw());
    v
}

fn boundaries() {
    for n in [i32::MIN, 0, i32::MAX] {
        observe([Available::MinContent, Available::Definite(LayoutUnit::from_raw(n))], EnvRevision(u64::MAX));
    }
}

fn main() {
    interim_answers_only_a_root_and_recomposes_the_publication();
    unchanged_interim_publication_returns_the_accepted_tree();
    boundaries();
}
