    let provided=explicit.map(|b|crate::import::dtcg_doc(b,&|msg|refuse(baseline_error(1,&msg)))).transpose()?;
    let base=baseline_for(&doc,provided.as_ref(),kept,&fresh).map_err(refuse)?;
    let contexts=context_map(&base).ok_or_else(||refuse(baseline_error(3,"")))?;
