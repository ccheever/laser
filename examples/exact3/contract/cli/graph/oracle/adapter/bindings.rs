        use cli_k::bindings::CliGraphWord;
        let file = &mut self.units[unit].file;
        let mut bytes = Vec::new();
        let mut word = |s: &str| {
            let first = u32::try_from(bytes.len()).unwrap();
            bytes.extend_from_slice(s.as_bytes());
            CliGraphWord { first, last: bytes.len().try_into().unwrap() }
        };
        let types: Vec<_> = imported.into_iter().flat_map(|b| &b.types).map(|s| word(s)).collect();
        let values: Vec<_> = names.iter().map(|s| word(s)).collect();
        let shapes: Vec<_> = file.shapes.iter().map(|s| word(&s.name)).collect();
        let modules: Vec<_> = file.modules.iter().map(|m| word(&m.declared)).collect();
        let mut flags: Vec<_> = file.modules.iter().map(|m| u8::from(m.imported) | (u8::from(m.view_only)<<1)).collect();
        let result = cli_k::bindings::cli_graph_bind(&bytes, name.as_bytes(), &types, &values, &shapes, &modules,
            imported.is_some_and(|b| b.all), self.sources.linked_locals.contains(name), view_only, &mut flags).unwrap();
        if result!=0 {
            let i=usize::try_from(result).unwrap()-1;
            let (kind, row)=if i<types.len() {("type",types[i])} else {("value",values[i-types.len()])};
            let missing=std::str::from_utf8(&bytes[row.first as usize..row.last as usize]).unwrap();
            return Err(vec![super::name_error("contract-use-unknown",
                format!("{described}, exports no {kind} named `{missing}`"), span)]);
        }
        for (module, bits) in file.modules.iter_mut().zip(flags) {
            module.imported = bits & 1 != 0;
            module.view_only = bits & 2 != 0;
        }
