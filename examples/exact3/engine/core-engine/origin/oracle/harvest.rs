use exact_core_engine::{CoreEngine, HostInputs};
use exact_engine_api::*;
use exact_plan::Plan;
use std::io::Write;
include!("fixtures.in");

#[test]
fn harvest() {
    let mut out = std::fs::File::create(std::env::var("ORIGIN_CAPTURE").unwrap()).unwrap();
    let plan = compile(DRAFT);
    let mut engine = CoreEngine::new(&plan, 3, host()).unwrap();
    writeln!(out,"clock 0 0 {} {} 0",engine.clock_to(0.) as u32, engine.now_ms().to_bits()).unwrap();
    engine.open("/").unwrap();
    let mut seed = 375u32;
    for _ in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let dark = seed & 0x10000 != 0;
        writeln!(out,"dark {} {} {} {}", engine.platform_dark() as u8, dark as u8,
            engine.set_platform_dark(dark) as u8, engine.platform_dark() as u8).unwrap();
    }
    for t in [-0., -1., f64::INFINITY, f64::NEG_INFINITY, f64::NAN,
              9007199254740992., 4., 5., 12., 3.] {
        let start = engine.now_ms().to_bits();
        let verdict = engine.clock_to(t);
        writeln!(out,"clock 1 {} {} {} {}", t.to_bits(), verdict as u32,
            engine.now_ms().to_bits(), start).unwrap();
    }
}
