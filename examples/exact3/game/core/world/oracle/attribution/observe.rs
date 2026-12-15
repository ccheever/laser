
#[test]
fn record_attribution() {
    use std::any::type_name;
    let a = start(true).prove_scratch(8).unwrap_err();
    std::fs::write("observed.txt", format!(
        "{}\n{}\n{}\n{}\n{}\n", type_name::<Buffer>(), type_name::<Leaking>(),
        a.tick.0, a.types.join(","), a
    )).unwrap();
}
