            let mut chunk = [0; 128];
            let mut chars = "".chars();
            let mut index = 0;
            let mut scalar = u32::MAX - 1;
            loop {
                let part = crate::gc::gc_scratch_text(
                    self.tick.0, self.types.len() as u64, index, scalar, &mut chunk,
                ).unwrap();
                let text = std::str::from_utf8(&chunk[..part.written as usize]).unwrap();
                f.write_str(text)?;
                index = part.index;
                match part.action {
                    0 => return Ok(()),
                    1 => chars = self.types[index as usize].chars(),
                    2 => {}
                    _ => return Err(std::fmt::Error),
                }
                scalar = chars.next().map(u32::from).unwrap_or(u32::MAX);
            }
