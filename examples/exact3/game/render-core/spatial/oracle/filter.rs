            let mut state = [0; 7];
            let mut end = 0;
            let mut run = 0;
            let count = 1 + chunk.rest.len() as u32;
            let band = |i: u32| {
                if i == 0 { &chunk.first } else { &chunk.rest[i as usize - 1] }
            };
            loop {
                match k::rc_spatial_plan(&mut state, a, b, offset, count, end).unwrap() {
                    0 => break,
                    1 | 2 => {
                        self.filter_step(1, 0, 0);
                        end = band(state[1]).end;
                    }
                    3 => {
                        let (lo, hi) = (state[5], state[6]);
                        let step = k::rc_span_step(run, lo, hi, lo < hi && visible(band(state[1]))).unwrap();
                        if step as u32 != 0 {
                            self.emit(&mut output, (step as u32 - 1, lo));
                        }
                        run = step >> 32;
                    }
                    _ => unreachable!(),
                }
            }
            if run != 0 {
                self.emit(&mut output, (run as u32 - 1, b));
            }
