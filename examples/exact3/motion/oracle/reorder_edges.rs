#[test]
fn hidden_velocity_missing_port_and_still() {
    use exact_motion::gesture::reorder::ReorderViewport;
    use PointerPhase::*;
    for still in [false, true] {
        let mut engine = Engine::new();
        engine.set_still(still);
        let mut rt = GestureRuntime::new();
        let r = rt.reorder_mut();
        let (list, handles) = make_list(
            7,
            "café",
            Some("clé"),
            0.,
            0.,
            100.,
            72.,
            0.,
            4,
            0..4,
            32.,
            10,
            20,
            &["a", "漢", "c", "d"],
        );
        let mut bad = list.clone();
        bad.slots[1].key = "a".into();
        r.sync_lists(vec![bad], handles.clone(), &mut engine, 0.);
        let mut disabled = handles.clone();
        disabled[0].disabled = true;
        r.sync_lists(vec![list.clone(), list.clone()], disabled, &mut engine, 0.);
        r.step_pointer_root(7, Down, 5., 5., 0., &[20, 21], 0., &mut engine);
        r.available_actions(20);
        r.sync_lists(vec![list.clone()], handles.clone(), &mut engine, 0.);
        r.step_pointer_root(7, Down, 5., 5., 0., &[20], 0., &mut engine);
        r.measure_armed_row(|_| None);
        r.step_pointer_root(7, Down, 5., 5., 0., &[20], 0., &mut engine);
        r.step_pointer_root(7, Move, 5., f64::NAN, 0., &[], 0., &mut engine);
        r.step_pointer_root(8, Move, 5., 80., 0., &[], 0., &mut engine);
        r.step_pointer_root(7, Move, 10., 11., 0., &[], 0., &mut engine);
        r.is_row_hidden(10, &engine);
        r.is_row_hidden(11, &engine);
        r.refresh_viewports(|_| None, None, 0., &mut engine);
        r.refresh_viewports(
            |_| {
                Some(ReorderViewport {
                    origin: [2., 4.],
                    size: [100., 72.],
                    maximum: 56.,
                    extent: 128.,
                    ..Default::default()
                })
            },
            None,
            0.,
            &mut engine,
        );
        r.step_scroll(7, 80., 0., &mut engine);
        for i in 0..11 {
            let t = if i == 0 {
                0.12
            } else {
                0.21 + i as f64 * 0.001
            };
            r.step_pointer_root(
                7,
                Move,
                100. - i as f64 * 6.,
                -120. + i as f64 * 18.,
                t,
                &[],
                0.,
                &mut engine,
            );
        }
        r.step_pointer_root(7, Up, 40., 60., 0.23, &[], 0., &mut engine);
        r.advance(1.3, &mut engine);
        r.advance(20., &mut engine);
        r.step_pointer_root(7, Down, 5., 5., 21., &[20], 0., &mut engine);
        r.step_pointer_root(7, Move, 5., 80., 21.1, &[], 0., &mut engine);
        r.step_pointer_root(7, LostCapture, 5., 80., 21.2, &[], 0., &mut engine);
        r.sync_lists(vec![], vec![], &mut engine, 21.3);
    }
}
