use exact_core_cost::k::*;
pub fn launch<T>(open: fn() -> T) {
    let arg = std::env::args().nth(1).unwrap_or_default();
    if !cc_launch(arg.as_bytes()).unwrap() {
        return;
    }
    let (engine, cost) = exact_engine_cost::measured(open);
    let mut d = [0; 128];
    let n = cc_report(cost.instructions, cost.ns, &mut d).unwrap();
    println!("{}", std::str::from_utf8(&d[..n as usize]).unwrap());
    std::mem::forget(engine);
}
