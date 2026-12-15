        let mut placement=vec![0;5+3*expanded.len()];
        let count=cl_ffi::cl_styles_state_place(
            &crate::lower_select_k::names(expanded),
            u32::try_from(class_len).unwrap(),u32::try_from(folded.len()).unwrap(),
            disabled_look::styled(&base), &mut placement,
        ).unwrap();
        crate::tags::record("state_place");
        assert_eq!(count as usize,expanded.len());
        let class_len=placement[1] as usize;
        let base_len=placement[2] as usize;
        let pressed=placement[3] as usize;
        let mut output=vec![None;placement[0] as usize];
        let origin=folded.iter().map(|row| u8::from(row.4)).collect::<Vec<_>>();
        let mut classes=vec![0;output.len()-base_len];
        let mut early=vec![0;base_len];
        let used=cl_ffi::cl_styles_state_finish(&placement,&origin,&mut early,&mut classes).unwrap();
        crate::tags::record("state_finish");
        assert_ne!(used,u32::MAX);
        for (i,(a,entry)) in expanded.iter().zip(placement[5..].chunks_exact(3)).enumerate() {
            let at=entry[2] as usize;
            match entry[1] {
                0=>continue,
                3=>{output[at]=Some(a.clone());continue;}
                1|2|4|5=>(),
                _=>panic!("invalid press placement"),
            }
            let start=plan[2+3*i] as usize+1;
            let mut row=press_row(&Attr{name:a.name[start..].to_string(),..a.clone()},&base)?;
            if entry[1]==1 {continue;}
            row.name=a.name.clone();
            output[at]=Some(row);
        }
        let mut folds=vec![];
        for (i,(name,value,span,written,_,fold)) in folded.into_iter().enumerate() {
            output[base_len+i]=Some(Attr{name,value,span,written});
            folds.push(fold);
        }
        let attrs=output.into_iter().map(Option::unwrap).collect();
        Ok(Some(Folded {
            attrs,
            looks,
            disabled_look:placement[4]!=0,
            class_len,
            base_len,
            pressed,
            early:early[..used as usize].iter().map(|&i| i as usize).collect(),
            by_class:classes.into_iter().map(|flag| flag!=0).collect(),
            folds,
        }))
