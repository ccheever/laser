        let mut steps = [0; 256];
        let count = laser_style::ks_style_props_decode_patch(&mask.words, &mut steps).unwrap();
        for &step in &steps[..count as usize] {
            if step == 256 {
                crate::style::decode_grid_rows(&mut out, mask, r)?;
                continue;
            }
            match StyleId::from_bit(step).unwrap() {
                /* fields */
                _ => unreachable!(),
            }
        }
