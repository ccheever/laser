        match draw_k::ce_core_drawing_new(core.view.scene.session(),incarnation.session(),
                core.session.is_some(),requires_draws(&core.plan,drawers),scale.to_bits()).unwrap() {
            0 => (),
            1 => return Err("take the drawing incarnation from the session that owns this engine".into()),
            2 => return Err("select Canvas 2D before boot, for a plan that names a registered drawer".into()),
            3 => return Err("supply a positive finite Canvas 2D scale".into()),
            _ => unreachable!(),
        }
