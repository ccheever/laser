    pub fn validate_domain(&self) -> Result<(), StyleDomainError> {
        self.check_finite().map_err(StyleDomainError::NonFinite)?;
        let mut transition = None;
        let mut animation = None;
        let mut last = 0;
        let mut valid = true;
        loop {
            let step = laser_style::ks_style_props_validate_domain(&self.mask.words, last, valid).unwrap();
            if step == 1 { return Ok(()); }
            assert_ne!(step, 0);
            if step < 0 {
                let error = (-1-step) as u32;
                let id = StyleId::from_bit(error & 255).unwrap();
                use StyleDomainError::*;
                return Err(match error >> 8 {
                    0 => InvalidLineHeight,
                    2 => AutoNotAdmitted(id),
                    3 => PercentNotAdmitted(id),
                    5 => InvalidGridTrack(id),
                    6 => InvalidGridSpan(id),
                    7 => InvalidTransition(transition.unwrap()),
                    8 => InvalidAnimation(animation.unwrap()),
                    _ => unreachable!(),
                });
            }
            last = step as u32;
            let row = self.get(StyleId::from_bit(last & 255).unwrap());
            valid = match ((last >> 8) & 255, row) {
                (1, RowValue::LineHeight(v)) => v.is_valid(),
                (2, RowValue::Dimension(v)) => !matches!(v, Dimension::Auto),
                (3, RowValue::Dimension(v)) => !v.has_percent(),
                (5, RowValue::Tracks(v)) => v.is_valid(),
                (6, RowValue::Placement(v)) => v.is_valid(),
                (7, RowValue::Transitions(v)) => {
                    transition = v.validate().err();
                    transition.is_none()
                }
                (8, RowValue::Animations(v)) => {
                    animation = v.validate().err();
                    animation.is_none()
                }
                (9, RowValue::Animations(v)) => {
                    animation = v.validate_ending().err();
                    animation.is_none()
                }
                _ => unreachable!(),
            };
        }
    }
