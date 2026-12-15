    let mut names=Vec::new();
    let mut shapes=Vec::new();
    for d in tx_docs {
        shapes.extend([u32::try_from(names.len()).unwrap(),d.route_name.len().try_into().unwrap(),
            u32::from(d.has_inline_tabs)|(u32::from(d.has_reactive_each)<<1)|(u32::from(d.has_cold_handlers)<<2)]);
        names.extend_from_slice(d.route_name.as_bytes());
    }
    let mut selected=vec![0;tx_docs.len()];
    let count=transaction_k::web_transaction_shapes(&names,&shapes,&mut selected).unwrap();
    assert!(count>=0);
    let mut identifiers=Vec::new();
    let mut positions=Vec::new();
    let mut set_ends=Vec::new();
    for (doc,include) in tx_docs.iter().zip(selected) {
        if include==0 {continue}
        let html=std::str::from_utf8(files.get(&doc.file).ok_or("Missing tx document")?)
            .map_err(|e|e.to_string())?;
        let script=extract_tx_script(html)?;
        let wrapped=crate::tx_patch::write_tx(script.len(),|dst|
            transaction_k::web_transaction_session_probe(script.as_bytes(),dst)).unwrap();
        let (bound,written)=chunk_api::session_names(&wrapped)?;
        for entries in [bound,written] {
            for s in entries {
                positions.extend([u32::try_from(identifiers.len()).unwrap(),s.len().try_into().unwrap()]);
                identifiers.extend_from_slice(s.as_bytes());
            }
            set_ends.push(u32::try_from(positions.len()/2).unwrap());
        }
    }
    let canonical_session=crate::tx_patch::write_tx(identifiers.len(),|dst|
        transaction_k::web_transaction_session(&identifiers,&positions,&set_ends,defer_nav,dst)).unwrap();
