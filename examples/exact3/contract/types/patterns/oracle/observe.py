"""Log the declarations actually reached in the Rust reference."""
def instrument(src):
    p=src/"persist.rs"
    s=p.read_text()
    s=s.replace("let root = &file.components",'''let data=crate::harvest::input::settings(file,types,expanded);
    let mut sites=Vec::<u32>::new();
    let root = &file.components''')
    s=s.replace("for p in &child.persist {","for p in &child.persist {sites.push(sites.len()as u32);")
    trace='crate::harvest::record("persist",&data.p,&data.a,"","","",0,&sites.iter().flat_map(|n|n.to_le_bytes()).collect::<Vec<_>>());'
    s=s.replace("let Some(ct) = types.components.first() else {","let Some(ct) = types.components.first() else {"+trace)
    s=s.replace("for p in &expanded.root.persist {","let count=sites.len()as u32;for(i,p)in expanded.root.persist.iter().enumerate(){")
    s=s.replace("if let Some(message) = refusal", "sites.extend([count+i as u32,slot.unwrap()as u32]);if let Some(message) = refusal")
    s=s.replace("\n}\n\n#[cfg(test)]","\n"+trace+"\n}\n\npub(crate) fn test_refusal(name:&str,t:&Ty)->Option<String>{refusal(name,t)}\n#[cfg(test)]")
    p.write_text(s)
    p=src/"properties.rs"
    s=p.read_text().replace("fn strip_old_calls(","pub(crate) fn strip_old_calls(")
    s=s.replace("let mut prop_scope = scope.clone();",'''let mut prop_scope = scope.clone();
    let mut selected=0u32;
    let mark=sink.errors.len();''')
    s=s.replace("prop_scope.push(","selected=ai as u32+5;prop_scope.push(")
    trace='crate::harvest::predicates::head(c,prop,&sink.errors[mark..],'
    s=s.replace("            return;","            "+trace+"0); return;")
    s=s.replace("    for line in &prop.lines {","    "+trace+"if selected!=0{selected}else if allow_old{3}else{2});for line in &prop.lines {")
    p.write_text(s)
    # Observe successful visit sequences in the reference implementation.
    # Early returns stay in the whole-application comparison.
    p=src/"match_arms.rs"
    s=p.read_text()
    for family,(name,end) in enumerate([("infer_expr_match","check_view_match"),("check_view_match","check_view_let"),("collect_owner_match_arms","collect_owner_each"),("check_view_with_style","check_view_section"),("check_view_section","collect_owner_match_arms")]):
        lo=s.index("pub(crate) fn "+name+"(")
        hi=s.index("pub(crate) fn "+end+"(")
        part=s[lo:hi]
        count="arms" if family<3 else "attrs"
        trace='let mut trace=Vec::<u32>::new();'
        finish='crate::harvest::visits::trace('+str(family)+','+count+'.len(),'+('when.is_some()' if family==4 else 'false')+',trace);'
        push=f'trace.push((trace.len()as u32)<<3|{family});'
        if family<2:
            part=part.replace("for arm in arms {",trace+"for arm in arms {"+push)
            key="check_exhaustive(&kind" if family==0 else "sink.keep_unit(check_exhaustive("
            part=part.replace(key,"trace.push(5);"+finish+key)
        elif family==2:
            part=part.replace("for (i, arm) in arms.iter().enumerate() {",trace+"for (i, arm) in arms.iter().enumerate() {"+push)
            part=part.replace("\n    complete\n","\n    "+finish+"complete\n")
        else:
            part=part.replace("for a in attrs {",trace+"for a in attrs {"+push)
            part=part.replace("if let Some(cond) = when {","if let Some(cond) = when {trace.push(6);")
            part=part.replace("checks::check_view(body,","trace.push(7);"+finish+"checks::check_view(body,")
        assert part.count(finish)==1,name
        s=s[:lo]+part+s[hi:]
    p.write_text(s)
