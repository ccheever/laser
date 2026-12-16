            let index=render.attempt.index as usize;
            if engine_k::te_selection_cached(&render.attempt).unwrap() {
                let line=render.best_line.take().unwrap();
                let finished=self.render.take().unwrap();
                self.break_cursor=finished.choices[index]+1;
                self.regular_buf=finished.choices;
                self.emergency_buf=finished.earlier;
                return Poll::Ready(Some(line));
            }
