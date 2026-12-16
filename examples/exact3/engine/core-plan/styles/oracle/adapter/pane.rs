        let next = self.overrides();
        let mut loans = vec![None];
        let mut loan = |value: Option<StyleOperand>| {
            if let Some(i) = loans.iter().position(|x| *x == value) { return i as u64; }
            loans.push(value);
            (loans.len() - 1) as u64
        };
        let prior = previous.map(|v| loan(v.map(StyleOperand::Value)));
        let requested = next.map(|v| loan(v.map(StyleOperand::Value)));
        let live = PANE_PROPS.map(|prop| loan(turn.inline_style_value(slot, prop)));
        let mut saved = self.props.map(loan);
        let mut result = [0; 8];
        let changes = crate::styles::ffi::cp_styles_pane_apply(
            &prior, &requested, &live, &mut saved, &mut result).unwrap();
        assert!(changes < 256);
        for (i, prop) in PANE_PROPS.into_iter().enumerate() {
            self.props[i] = loans[saved[i] as usize];
            if changes & (1 << i) != 0 {
                turn.set_style_value(slot, prop, loans[result[i] as usize])?;
            }
        }
        Ok(())
