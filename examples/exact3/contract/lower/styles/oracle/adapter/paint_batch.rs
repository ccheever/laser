    pub(super) fn declare_decorations(&mut self, file: &File) -> Result<(), LowerError> {
        let counts: Vec<_> = file.decorations.iter()
            .map(|decl| u32::try_from(decl.attrs.len()).unwrap())
            .collect();
        let mut state = [0; 6];
        let mut rows = Vec::new();
        let mut reply = 0;
        let mut failure = None;
        loop {
            let code = cl_ffi::cl_styles_paint_batch(&counts, reply, &mut state).unwrap();
            crate::tags::record("decoration_batch");
            let index = code as u32 as usize;
            let op = code >> 32;
            match op {
                3 => return Ok(()),
                4 => return Err(failure.unwrap()),
                1 | 2 => {}
                _ => panic!("invalid decoration batch request"),
            }
            let declaration = &file.decorations[state[2] as usize];
            let checked = if op == 1 {
                let attr = &declaration.attrs[index];
                crate::lower_paint_k::expand(&declaration.name, attr, &mut state[..2], &mut rows)
                    .and_then(|(id, value, ty)| {
                        let component = Attr { value, ..attr.clone() };
                        self.check_style(&component, &[id], &ty, &[], &Scope::default())
                    })
            } else {
                let phase = self.decorations.insert(&declaration.name, &rows[..index]);
                crate::lower_paint_k::publish(&declaration.name, phase, declaration.span)
            };
            reply = match checked {
                Ok(()) => op as u32,
                Err(error) => {
                    failure = Some(error);
                    3
                }
            };
        }
    }

