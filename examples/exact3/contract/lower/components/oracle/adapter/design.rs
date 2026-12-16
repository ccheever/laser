    // OnceCell owns the stable Rust borrows. K requests the checker
    // once and retains the result or refusal across both consumers.
    let folding=std::cell::OnceCell::new();
    let families=std::cell::OnceCell::new();
    let phase=std::cell::Cell::new([0u32;5]);
    let source=u32::from(file.design.is_some())+2*u32::from(!file.package_designs.is_empty())+4*u32::from(file.theme.is_some());
    let folded=||{
        use cl_ffi::ffi::cl_components_fold;
        let mut state=phase.get();
        let action=cl_components_fold(1,source,0,&[],&[],&[],&mut state,&mut []).unwrap();
        if action==1 {
            let answer=crate::theme::lint_folding(file);
            let mut map=BTreeMap::new();
            if let Some(f)=&answer {
                let design=&f.design;
                // Each table in the checked design is a single borrowed
                // table at handle zero. The checker keeps its private
                // fallback and dial tables. Only lend CSS ordinals here.
                let header=[0,0,0,0,if design.exports.is_some(){0}else{u32::MAX},0,0,0,
                    0,0,0,f.tuples as u32,0,u32::MAX,u32::MAX];
                let mut names=Occurrences::default();
                for t in &f.tokens {names.add(t.name.as_bytes());}
                let mut rows=vec![];
                let mut values=vec![];
                for (t,id) in f.tokens.iter().zip(names.resolve(false).0) {
                    values.extend(t.values.iter());
                    rows.extend([id,t.kind as u32,values.len() as u32]);
                }
                let css:Vec<_>=(0..values.len() as u32).collect();
                let mut out=vec![0;2*f.tokens.len()+values.len()];
                assert_eq!(cl_components_fold(1,source,1,&header,&rows,&css,&mut state,&mut out).unwrap(),3);
                let mut at=0;
                for _ in 0..state[3] {
                    let t=&f.tokens[out[at] as usize];
                    let end=at+2+out[at+1] as usize;
                    map.insert(t.name.clone(),out[at+2..end].iter().map(|&id|values[id as usize].css()).collect());
                    at=end;
                }
            } else {
                assert_eq!(cl_components_fold(1,source,2,&[],&[],&[],&mut state,&mut []).unwrap(),2);
            }
            assert!(families.set(map).is_ok());
            assert!(folding.set(answer).is_ok());
            phase.set(state);
        }
        match state[2] {
            2=>None,
            3=>folding.get().unwrap().as_ref(),
            _=>panic!("invalid folding lease"),
        }
    };
