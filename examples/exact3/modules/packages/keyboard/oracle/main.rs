use exact_module_doubles::*;
use exact_module_schema::Target;
use exact_pkg_keyboard::*;
fn main() {
    println!("{}", serde_json::to_string(&schema()).unwrap());
    streams();
    queued_dismiss();
    let env = StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: exact_module_door::Binding::Double,
    };
    let state = KeyboardReducer.initial_state();
    for name in ["dismiss", "keyboard-metrics", "", "Dismiss", "dismiss!"] {
        for (i, input) in [
            ReducerInput::Call {
                request_id: 1,
                operation: name.into(),
                args: Default::default(),
            },
            ReducerInput::Stimulus {
                kind: name.into(),
                payload: serde_json::Value::Null,
            },
        ]
        .iter()
        .enumerate()
        {
            let (_, eff) = KeyboardReducer.step(&state, input, &env);
            let tag = match &eff[..] {
                [] => 0,
                [ReducerEffect::Reply { .. }] => 1,
                [ReducerEffect::EmitStream { .. }] => 2,
                _ => panic!(),
            };
            println!("kb_reduce(kind: {},name: b{name:?})=={tag}", i + 1);
        }
    }
}
use exact_module_door::streams::HostClockMode::*;
use native::*;
fn m(h: u32, d: u32) -> KeyboardMetrics {
    KeyboardMetrics {
        visible: h != 0,
        height_px: h,
        duration_ms: d,
        curve: KeyboardCurve::IosKeyboardSpring,
        focused_field_id: None,
    }
}
fn streams() {
    let mut seed = 1172u32;
    for h in [0, 10, 120, 312, 280, 340, 300, 4096, u32::MAX]
        .into_iter()
        .chain((0..12).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed
        }))
    {
        let duration = match h {
            340 => 150,
            280 | 300 => 200,
            _ => 250,
        };
        let item = m(h, duration);
        let expected = keyboard_metrics_json(&item).to_string();
        println!("kb_wire(height: {h},duration: {duration},expected: b{expected:?})");
    }
    for (p, f) in [(4, 8), (32, 64), (1, 1), (0, 10)] {
        let mut host = KeyboardNativeHost::new_real(GraphicalFrame);
        let mut total = 0;
        for frame in 0..f {
            for j in 0..p {
                host.observe_metrics(frame * 16 + j, m(100 + ((frame + j) % 200) as u32, 250));
            }
            if let Some(v) = host.on_display_frame() {
                total += v["heightPx"].as_u64().unwrap()
            }
        }
        for _ in 0..f {
            assert!(host.on_display_frame().is_none())
        }
        println!(
            "kb_law(pushes: {p},frames: {f},emitted: {})=={total}",
            host.emitted_metrics().len()
        );
    }
    for mode in [GraphicalFrame, HeadlessSessionClock] {
        let mut e = RealKeyboardEdge::new(mode);
        e.set_accessory_items(vec!["bold".into(), "done".into()]);
        let n = e.accessory_items().len();
        e.push_metrics(10, m(120, 250));
        e.push_metrics(12, m(312, 250));
        let h = e.drain_on_frame().unwrap().height_px;
        e.dismiss_keyboard(15).unwrap();
        let after = e.drain_on_frame().unwrap().height_px;
        e.destroy();
        println!(
            "kb_real(mode: {},items: {n},first: {h},last: {after},dismissals: {},accepted: {})",
            mode as u32,
            e.dismiss_count(),
            e.push_metrics(1, m(300, 200))
        );
    }
}
