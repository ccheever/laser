        for (i, step) in steps.iter().enumerate().skip(1) {
            let prev = &steps[i-1];
            let next = steps.get(i+1).map_or(0, |n| n.flags);
            match crate::dt_ffi::dt_suggest_frame(prev.flags, step.flags, next).unwrap() {
                1 => self.frame(step.ran[0].1, prev, &steps[i+1]),
                2 => self.frame("", prev, step),
                0 => (),
                _ => unreachable!(),
            }
        }
