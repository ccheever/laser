            match engine_k::te_selection_painted(&mut render.attempt,
                render.earlier.len().try_into().unwrap(),used,render.width).unwrap() {
                1 => (),
                2 => render.best_line=Some(line),
                3 => {
                    render.choices=core::mem::take(&mut render.earlier);
                    render.best_line=None;
                }
                4 => {
                    let finished=self.render.take().unwrap();
                    if !finished.wrap_newline { self.break_cursor=finished.choices[index]+1; }
                    self.regular_buf=finished.choices;
                    self.emergency_buf=finished.earlier;
                    return Poll::Ready(Some(line));
                }
                _ => unreachable!(),
            }
        }
    }
}

