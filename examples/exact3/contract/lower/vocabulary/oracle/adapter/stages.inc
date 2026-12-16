let file=std::cell::OnceCell::new();
    let mut types=None;
    let mut analysis=None;
    let mut handles=Vec::new();
    let root=if asset_root.is_some() { 0 } else { u32::MAX };
    // Keep the displayed messages alive until K returns the ordered IDs.
    let mut text:Vec<String>=Vec::new();
    for _ in 0..=4 {
        let ids:Vec<_>=(0..u32::try_from(text.len()).unwrap()).collect();
        let mut order=vec![u32::MAX;text.len()];
        let stage=crate::cl_ffi::cl_editor_grammar_job(root,&handles,&ids,&mut order).unwrap();
        match stage {
            0=>match contract_syntax::parse(src) {
                Ok(v)=>assert!(file.set(v).is_ok()),
                Err(e)=>text.push(e.to_string()),
            },
            1=>match contract_types::check(file.get().unwrap(),crate::tags::style) {
                Ok(v)=>types=Some(v),
                Err(e)=>text.push(e.to_string()),
            },
            2=>match contract_analyze::check(types.as_ref().unwrap()) {
                Ok(v)=>analysis=Some(v),
                Err(e)=>text.push(e.to_string()),
            },
            3=>if let Err(errs)=crate::lower_all(types.as_ref().unwrap(),analysis.as_ref().unwrap(),
                asset_root,false,crate::Profile::Web,None) {
                text.extend(errs.into_iter().map(|e|e.to_string()));
            },
            4=>return Ok(()),
            5=>return Err(order.into_iter().map(|id|std::mem::take(&mut text[id as usize])).collect()),
            _=>panic!("bad editor reply {stage}"),
        }
        handles.push(if text.is_empty(){stage}else{u32::MAX});
    }
    unreachable!("editor provider exceeded four stages")
