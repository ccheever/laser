            let mut pen = engine_k::TeSelectionPen { x, ..Default::default() };
            let n = glyphs.len().try_into().unwrap();
            let mut cell = run_start;
            loop {
                let index = engine_k::te_intrinsic_index(pen.index,n,cache.run.level.0.into()).unwrap();
                let glyph = glyphs.get(index as usize);
                let c = self.flow.cells.get(cell);
                let byte = if cell == seg_end { fit_end_byte } else { self.flow.byte(cell) };
                match engine_k::te_intrinsic_glyph(&mut pen,n,glyph.map_or(0,|g|g.cluster),
                    byte.try_into().unwrap(),glyph.map_or(0.,|g|g.advance),
                    c.is_some_and(|v|v.is_text()),c.is_some_and(|v|v.ch()==' '),
                    style.letter_spacing.raw(),style.word_spacing.raw(),cell==seg_end).unwrap() {
                    0 => return None,
                    1 => (),
                    2 => cell+=1,
                    3 => break,
                    _ => unreachable!(),
                }
            }
            x = pen.x;
