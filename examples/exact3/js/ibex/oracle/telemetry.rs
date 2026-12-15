use super::*;
use std::io::Write;

#[test]
fn engine_meter() {
    let mut f = std::fs::File::create(std::env::var("IBX_TELEMETRY").unwrap()).unwrap();
    for (i, init) in ["", "Math.random();"].into_iter().enumerate() {
        let module = exact_js_ibex_compile::compile_module(
            "measure.js",
            &format!("{init} export function run() {{ return 3; }}"),
        )
        .unwrap();
        let mut engine = IbexEngine::new(EngineConfig {
            runaway_timeout_ms: 0,
            ..Default::default()
        })
        .unwrap();
        writeln!(f, "@export_abi\npub fn test_ibx_meter_{i}() -> bool:\n\tvar m=IbxMeter(captures: 0,resets: 0,fallbacks: 0,reused: 0,pumps: 0,fuel: 0,charged: 0)").unwrap();
        for _ in 0..3 {
            let before = engine.template_captures();
            engine.call_stateless(&module, "run", &[], None).unwrap();
            writeln!(f, "\tm=ibx_meter(prior: m,event: 4,a: 0,b: 0)").unwrap();
            if engine.template_captures() != before {
                writeln!(f, "\tm=ibx_meter(prior: m,event: 1,a: 0,b: 0)").unwrap();
            }
            let event = if engine.last_used_template() { 2 } else { 3 };
            writeln!(f, "\tm=ibx_meter(prior: m,event: {event},a: 0,b: 0)").unwrap();
            writeln!(
                f,
                "\tm=ibx_meter(prior: m,event: 6,a: {},b: {})",
                engine.last_fuel_spent(),
                engine.last_charged_bytes()
            )
            .unwrap();
            writeln!(f,"\tif m.captures!={} or m.resets!={} or m.fallbacks!={} or m.reused!={}: return false",engine.template_captures(),engine.template_resets(),engine.fresh_fallbacks(),u64::from(engine.last_used_template())).unwrap();
            writeln!(
                f,
                "\tif m.pumps!={} or m.fuel!={} or m.charged!={}: return false",
                engine.last_pumps(),
                engine.last_fuel_spent(),
                engine.last_charged_bytes()
            )
            .unwrap();
        }
        writeln!(f, "\treturn true").unwrap();
    }
}
