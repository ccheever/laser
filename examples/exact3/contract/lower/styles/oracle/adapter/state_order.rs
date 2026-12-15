        let mut folded: Vec<(String, Expr, Span, bool, bool, Fold)> = Vec::new();
        let mut looks: Vec<(String, Vec<Attr>)> = Vec::new();
        let mut implicit=Vec::new();
        for (name,_) in implied {
            implicit.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
            implicit.extend(name.as_bytes());
        }
        let mut keys = vec![];
        for (state, ..) in &parts {
            keys.extend(u32::try_from(state.len()).unwrap().to_le_bytes());
            keys.extend(state.as_bytes());
        }
        let mut order = vec![0; 3 * parts.len()];
        let length = cl_ffi::cl_styles_state_order(&keys,checked.is_some(),disabled.is_some(),&mut order).unwrap();
        crate::tags::record("state_order");
        let mut table = vec![0;4];
        for step in order[..length as usize].chunks_exact(3) {
            let (name,row,class) = &parts[step[0] as usize];
            let bucket = step[2] as usize;
            if step[1]==0 && bucket>looks.len() { looks.push((name.to_string(),Vec::new())); }
            for (l,v) in longhands(row)? {
                table.resize(table.len()+6+l.len(),0);
                let result = cl_ffi::cl_styles_state_write(l.as_bytes(),step[2],*class,&mut table).unwrap();
                crate::tags::record("state_write");
                assert_ne!(result,u64::MAX);
                let previous = (result as u32).checked_sub(1).map(|p| p as usize);
                let by_class = result>>32!=0;
                let (state,condition) = match step[1] {
                    0=>{
                        let rows=&mut looks[bucket-1].1;
                        if let Some(i)=previous { rows.remove(i); }
                        rows.push(Attr{name:l,value:v,..row.clone()});
                        continue;
                    }
                    1=>("checked",checked.as_ref().unwrap()),
                    2=>("disabled",disabled.as_ref().unwrap()),
                    _=>panic!("invalid state visit"),
                };
