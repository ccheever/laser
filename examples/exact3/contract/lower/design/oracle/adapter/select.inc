        let mut candidates=Vec::new();
        let mut exact=std::collections::HashMap::new();
        let mut ids=Vec::new();
        let mut flags=Vec::new();
        for (text,span,strict) in &self.literals {
            said.words.extend(words(text).map(str::to_string));
            for expr in expressions(text,&is_token) {
                let next=exact.len() as u32;
                ids.push(*exact.entry(expr).or_insert(next));
                flags.push(*strict as u8);
                candidates.push(Synthetic {expr:expr.to_string(),span:*span,strict:*strict});
            }
        }
        let mut selected=vec![0;ids.len()];
        let n=crate::ffi::cl_theme_scan_bind(&ids,&flags,&mut vec![0;exact.len()],&mut selected).unwrap();
        assert_ne!(n,u32::MAX);
        said.synthetic=selected[..n as usize].iter().map(|&i|candidates[i as usize].clone()).collect();
