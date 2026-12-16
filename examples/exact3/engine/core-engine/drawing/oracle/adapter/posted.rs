        use dk::actions as hook;
        let owner = hook::CeLifecycle { engine: 1, ..Default::default() };
        let draw = hook::CeCoreDrawing { engine: 1, ..Default::default() };
        let mut action = 0;
        let mut verdict = Verdict::Idle;
        loop {
            action = hook::ce_drawing_posted(owner, draw, action, verdict as u32).unwrap();
            match action {
                1 => verdict = self.core.resize_viewport_posted(viewport),
                2 => self.committed_inputs(),
                0 => return verdict,
                _ => unreachable!(),
            }
        }
