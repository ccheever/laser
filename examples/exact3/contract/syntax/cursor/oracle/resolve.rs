    #[inline(never)]
    fn resolve_calls(&mut self, file: &File, errors: &mut Vec<SyntaxError>) -> Vec<Deferred> {
        let free = std::mem::take(&mut self.free);
        let methods = std::mem::take(&mut self.methods);
        let mut text = vec![];
        let mut declared = vec![];
        let mut hidden = vec![];
        let mut calls = vec![];
        let mut edits = vec![];
        let mut key = |target: &mut Vec<u32>, name: &str| {
            target.push(text.len().try_into().unwrap());
            text.extend_from_slice(name.as_bytes());
            target.push(text.len().try_into().unwrap());
        };
        for f in &file.fns { key(&mut declared, &f.name); }
        for shape in &file.shapes { key(&mut declared, &shape.name); }
        let mut host = false;
        for component in &file.components {
            for action in &component.actions { key(&mut declared, &action.name); }
            host |= !component.members.lines.is_empty();
        }
        for h in &self.hidden { key(&mut hidden, &h.name); }
        let mut pending = Vec::new();
        for (name, error, changes, in_block) in free {
            key(&mut calls, &name);
            let start: u32 = edits.len().try_into().unwrap();
            edits.extend(changes.into_iter().map(Some));
            calls.extend([in_block as u32, start, edits.len().try_into().unwrap()]);
            pending.push((name, error, in_block));
        }
        for (name, _, in_block) in &methods {
            key(&mut calls, name);
            calls.extend([*in_block as u32, 0, 0]);
        }
        let mut plans = vec![0; pending.len() + methods.len()];
        let mut order = vec![0; edits.len()];
        let result = syntax_ffi::cs_p_call_plans(
            pending.len().try_into().unwrap(), host as u32, &text, &declared, &hidden,
            &calls, &mut plans, &mut order,
        ).unwrap();
        assert_eq!(result.status, 0);
        let mut deferred = vec![];
        let (free_plans, method_plans) = plans.split_at(pending.len());
        for (&plan, (name, error, in_block)) in free_plans.iter().zip(pending) {
            match plan {
                0 => (),
                1 => errors.push(error),
                3 => deferred.push(Deferred { name, if_action: false, in_block, error }),
                _ => panic!("unexpected free call plan"),
            }
        }
        for &id in &order[..result.value as usize] {
            self.edits.push(edits[id as usize].take().unwrap());
        }
        errors.append(&mut self.retired);
        for (&plan, (name, span, in_block)) in method_plans.iter().zip(methods) {
            if plan == 0 { continue; }
            let mut bytes = vec![0; 256 + 3 * name.len()];
            let size = syntax_ffi::cs_p_method_error(name.as_bytes(), plan, &mut bytes).unwrap();
            assert_ne!(size, u32::MAX);
            bytes.truncate(size as usize);
            let error = SyntaxError {
                id: "syntax-method-shadowed", message: String::from_utf8(bytes).unwrap(), span,
            };
            match plan {
                2 => errors.push(error),
                4 => deferred.push(Deferred { name, if_action: true, in_block, error }),
                _ => panic!("unexpected method plan"),
            }
        }
        deferred
    }
