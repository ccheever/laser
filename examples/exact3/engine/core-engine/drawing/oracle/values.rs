mod transport {
    extern crate alloc;
    include!(env!("CE_DRAW_TRANSPORT"));
}
fn main() {
    use exact_plan::Value as V;
    let rich = vec![
        V::str("葉"),
        V::str("a string longer than inline storage"),
        V::record(vec![V::Unit, V::NONE, V::some(V::Bool(false))]),
        V::list(vec![V::Bool(true), V::Number(12.5)]),
    ];
    let hex = |b: &[u8]| b.iter().map(|v| format!("{v:02x}")).collect::<String>();
    for (a, b) in [
        (vec![], vec![]),
        (vec![], vec![V::Unit]),
        (vec![V::Number(-0.)], vec![V::Number(0.)]),
        (vec![V::Number(f64::NAN)], vec![V::Number(f64::NAN)]),
        (
            vec![V::Number(f64::INFINITY)],
            vec![V::Number(f64::NEG_INFINITY)],
        ),
        (rich.clone(), rich.clone()),
        (rich.clone(), rich.into_iter().rev().collect()),
        (vec![V::list(vec![])], vec![V::record(vec![])]),
        (vec![V::str("chart")], vec![V::str("charts")]),
    ] {
        println!(
            "{} {} {} {}",
            hex(&transport::items(&a)),
            hex(&transport::items(&b)),
            u8::from(a == b),
            hex(&V::list(a).to_bytes())
        );
    }
}
