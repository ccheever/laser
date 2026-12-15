        let data=self.atoms.keys();
        let scopes=atom_scopes(&self.atom_scopes);
        let syntax = matches!(values::prop_syntax(&attr.name, PropId::Atoms), values::PropSyntax::Atoms);
        let text = if let Expr::Str(s, _) = &attr.value { Some(s.as_str()) } else { None };
        let names = text.unwrap_or_default();
        let sizes = cl_ffi::cl_styles_atom_workspace(
            names.as_bytes(),
            u32::try_from(data.len()).unwrap(),
            u32::try_from(scopes.len()).unwrap(),
        ).unwrap();
        crate::tags::record("atom_workspace");
        assert_ne!(sizes, u64::MAX);
        let mut plan = vec![0; (sizes >> 32) as usize];
        let mut message = vec![0; sizes as u32 as usize];
        let result=cl_ffi::cl_styles_atom_scoped(names.as_bytes(), &data, &scopes, attr.span.source_id, syntax, text.is_some(), &mut plan, &mut message).unwrap();
        crate::tags::record("atom_scoped");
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
        let (rows,paint)=self.atoms.gather(names,&plan[..4*count]);
