    let ok=compiled.is_ok();
    let errors=compiled.err().unwrap_or_default();
    let request=|e:&CompileError|cli_k::report::cli_report_request(ok,e.id.as_bytes(),e.span.line).unwrap();
    let mut mapped=Vec::new();
    let mapped_ok=warnings.iter().any(|w|request(w)==1) &&
        crate::lowered::compile_path_warned_with_holes_in(cx,path,src,
            contract_lower::CaptureSites::Mapped,false,contract_lower::Profile::Web,Some(&mut mapped)).0.is_ok();
    let mut names=vec![display.clone()];
    let mut texts=vec![Some(src.to_owned())];
    let mut candidates=vec![None];
    if errors.iter().any(|e|request(e)==2) {
        let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        let root=parent.canonicalize().unwrap_or_else(|_|parent.to_owned());
        if let Ok(items)=crate::sources::collect_use_fixes(cx,path,src,&root) {
            for uf in items {
                let name=display_for_target(path,&uf.path);
                let text=if uf.path==canonical || uf.path==path {src.to_owned()} else {
                    crate::workspace_policy::diagnostic_source(cx.policy.as_mut(),&uf.path,checked.texts.get(&uf.path)).unwrap_or_default()
                };
                candidates.push(use_fix_to_diagnostic_fix(&name,&text,&uf.lines));
                names.push(name);
                texts.push(Some(text));
            }
        }
    }
    let first=names.len();
    let err_count=errors.len();
    let warning_count=warnings.len();
    let mut input=Vec::new();
    for err in errors.into_iter().chain(warnings).chain(mapped) {
        names.push(err.file.as_deref().map_or_else(||display.clone(),|p|display_for_target(path,p)));
        input.push(Some(err));
        texts.push(None);
    }
    let mut buf=Vec::new();
    let mut rows=Vec::new();
    let word=|n:usize|u32::try_from(n).unwrap();
    for (i,name) in names.iter().enumerate() {
        let err=i.checked_sub(first).and_then(|j|input[j].as_ref());
        for value in [name.as_str(),err.map_or("",|e|e.id.as_str()),err.map_or("",|e|e.message.as_str())] {
            rows.extend([word(buf.len()),word(value.len())]);
            buf.extend_from_slice(value.as_bytes());
        }
        let s=err.map_or_else(Span::default,|e|e.span);
        rows.extend([s.source_id,s.line,s.col,s.end_col]);
    }
    let mut holes=Vec::new();
    let mut info=Vec::new();
    for (&(id,line,col,end),value) in &checked.holes {
        holes.extend([id,line,col,end]);
        info.push(value);
    }
    let mut dst=vec![0;names.len()*8];
    let n=cli_k::report::cli_report(&buf,&rows,&holes,word(first-1),word(err_count),word(warning_count),mapped_ok,&mut dst).unwrap();
    let mut diagnostics=Vec::new();
    for row in dst[first*8..usize::try_from(n).unwrap()*8].chunks_exact(8) {
        let index=row[1] as usize;
        let err=input[index-first].take().unwrap();
        let owner=row[4] as usize;
        let fdisp=&names[owner];
        let err_path=err.file.as_deref().unwrap_or(path);
        if owner==index {
            texts[owner]=Some(if err_path==path || err_path==canonical {src.to_owned()} else {
                crate::workspace_policy::diagnostic_source(cx.policy.as_mut(),err_path,checked.texts.get(err_path)).unwrap_or_default()
            });
        }
        let ftext=texts[owner].as_ref().unwrap();
        let hole=info.get(row[6] as usize).map(|h|(**h).clone());
        let mut fixes=Vec::new();
        let mut slot=row[7];
        while slot!=u32::MAX {
            fixes.extend(candidates[slot as usize].take());
            slot=dst[slot as usize*8+7];
        }
        if fixes.is_empty() && !ftext.is_empty() {
            fixes=fixes_for_error_with_hole(&err,hole.as_ref(),fdisp,ftext);
        }
        if fixes.is_empty() && !ftext.is_empty() {
            fixes.extend(sibling_use_fix(cx.policy.as_mut(),&err,err_path,fdisp,ftext));
        }
        diagnostics.push(CheckDiagnostic{error:err,hole,fixes});
    }
    let files=dst[..usize::try_from(n).unwrap()*8].chunks_exact(8)
        .filter(|r|r[0]==r[4]).map(|r|{
            let i=r[4] as usize;
            (std::mem::take(&mut names[i]),texts[i].take().unwrap())
        }).collect();
