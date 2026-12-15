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
        let mut by_class=vec![false;output.len()-base_len];
        let mut placed=Vec::new();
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
            match entry[1] {
                4=>placed.push(at),
                5=>by_class[at-base_len]=true,
                _=>(),
            }
        }
        let mut folds=vec![];
        for (i,(name,value,span,written,class,fold)) in folded.into_iter().enumerate() {
            output[base_len+i]=Some(Attr{name,value,span,written});
            by_class[i]=class;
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
            early:placed,
            by_class,
            folds,
        }))
