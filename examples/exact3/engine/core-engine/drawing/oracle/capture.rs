use exact_core_engine::{requires_draws, CoreDrawing, CoreEngine, HostInputs};
use exact_engine_api::{DrawSession, Engine, Metrics, StyledPlatform, Viewport};
use exact_plan::Plan;

struct Fixed;
impl StyledPlatform for Fixed {
    fn measure(&self, _: &exact_scene::text::Measurement<'_>) -> Metrics {
        Metrics::new(40.0, 16.0, 12.0)
    }
}

fn fixture() -> Plan {
    let source = include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/core-engine/src/drawing.rs"
    ));
    let chart = source
        .split_once("let source = \"\\\n")
        .unwrap()
        .1
        .split_once("\";")
        .unwrap()
        .0;
    contract::compile(&chart.replace("\\\"", "\""))
        .unwrap()
        .into()
}

fn constructors(plan: &Plan) {
    for (id, open, selected, scale) in [
        (2, true, false, 0.),
        (2, false, true, 1.),
        (1, true, true, 1.),
        (1, false, false, -1.),
        (1, false, true, 0.),
        (1, false, true, -0.),
        (1, false, true, -1.),
        (1, false, true, f64::INFINITY),
        (1, false, true, f64::NAN),
        (1, false, true, f64::MAX),
        (1, false, true, f64::from_bits(1)),
        (1, false, true, 1.),
    ] {
        let mut core = CoreEngine::new(
            plan.clone(),
            1,
            HostInputs {
                viewport: Viewport {
                    width: 200.,
                    height: 200.,
                    font: 16.,
                },
                platform: Box::new(Fixed),
                column: exact_core_plan::StyleColumn::Web,
            },
        )
        .unwrap();
        if open {
            core.open("/").unwrap();
        }
        let names = if selected { &["chart"][..] } else { &[] };
        let res = CoreDrawing::new(core, DrawSession::new(id).advance(), names, scale);
        let code = match res.err().as_deref() {
            None => 0,
            Some("take the drawing incarnation from the session that owns this engine") => 1,
            Some("select Canvas 2D before boot, for a plan that names a registered drawer") => 2,
            Some("supply a positive finite Canvas 2D scale") => 3,
            other => panic!("{other:?}"),
        };
        println!("new {id} {open} {selected} {} {code}", scale.to_bits());
    }
}

fn main() {
    let plan = fixture();
    let mut blank = plan.clone();
    blank.surfaces.clear();
    let names = ["chart", "Chart", "", "charts", "🌿"];
    let mut seed = 193u32;
    for i in 0..40 {
        let p = if i % 7 == 0 { &blank } else { &plan };
        let mut ids = Vec::new();
        for _ in 0..i % 9 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            ids.push((seed % 5) as usize);
        }
        let drawers: Vec<_> = ids.iter().map(|&j| names[j]).collect();
        assert!(p.surfaces.iter().all(|s| p.str(s.name) == names[0]));
        println!(
            "{}",
            format!(
                "select {} {} {}",
                p.surfaces.len(),
                requires_draws(p, &drawers),
                ids.iter()
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            )
            .trim_end()
        );
    }
    constructors(&plan);
    resource_cases();
    probes();
    record_cases();
    publications(&plan);
    motions();
}
