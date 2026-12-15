        let (data, aliases, mode) = atom_inputs(&self.atoms, &self.atom_scopes, attr.span.source_id);
        let syntax = matches!(values::prop_syntax(&attr.name, PropId::Atoms), values::PropSyntax::Atoms);
        let text = if let Expr::Str(s, _) = &attr.value { Some(s.as_str()) } else { None };
        let names = text.unwrap_or_default();
        let size = data.len() + aliases.len() + names.len();
        let mut plan = vec![0; (4 * names.len()).max(size / 8)];
        let mut message = vec![0; size * 2 + 256];
        let result=cl_ffi::cl_styles_atom_names(names.as_bytes(), &data, &aliases, mode, syntax, text.is_some(), &mut plan, &mut message).unwrap();
        crate::tags::record("atom_names");
        let count = result as u32 as usize;
        match result >> 32 {
            1 => (),
            2 => {
                let (id, message) = std::str::from_utf8(&message[..count]).unwrap().split_once('\0').unwrap();
                let id = match id {
                    "lower-attr-type" => "lower-attr-type",
                    "lower-atom-unknown" => "lower-atom-unknown",
                    "lower-atom-duplicate" => "lower-atom-duplicate",
                    _ => panic!("invalid atom list diagnostic"),
                };
                return err(id, message, attr.span);
            }
            _ => panic!("invalid atom list projection"),
        }
        let declarations: Vec<_> = self.atoms.values().collect();
        let mut rows = Vec::new();
        let mut paint = Vec::new();
        for entry in plan[..4 * count].chunks_exact(4) {
            let at = entry[0] as usize;
            let name = &names[at..at + entry[1] as usize];
            let declared = declarations[entry[2] as usize];
            atom_projection(&mut rows, &declared.row, name);

            for (state,bytes) in &declared.paint {
                paint.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
                paint.extend(name.as_bytes());
                paint.push(*state);
                paint.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
                paint.extend(bytes);
            }
        }
