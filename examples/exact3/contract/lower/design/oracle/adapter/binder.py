from pathlib import Path

def install(src):
    p=src/'theme/bind.rs'
    s=p.read_text()
    start=s.index('        let Some(value) = t.values.first()')
    end=s.index('            let at = &folding.design.tokens[i].value;',start)
    setup='''        let synthetic=t.name.strip_prefix('~').and_then(|n|n.parse::<usize>().ok());
        let name=match synthetic {
            Some(n)=>exprs[n].clone(),
            None=>folding.design.tokens[i].name.value.clone(),
        };
        let role=synthetic.is_none().then(||role_named(&name)).flatten();
        let profile=profiled.iter().find(|p|synthetic.is_none() && p.name==name).map(|p|p.value.as_str());
        let css:Vec<_>=t.values.iter().map(|v|v.css()).collect();
        let inherited_flags:Vec<_>=t.values.iter().map(|v|u8::from(matches!(v,forma::Value::Inherited(_)))).collect();
        let (ids,replacement,strings)=super::design_packet::css_ids(&css,profile);
        let mut mapped=vec![0;ids.len()];
        let flags=crate::ffi::cl_theme_bind(&ids,&inherited_flags,replacement,role.is_some(),&mut mapped).unwrap();
        assert_ne!(flags,u32::MAX);
        if flags==0 {continue;}
        if flags==1 {
'''
    s=s[:start]+setup+s[end:]
    start=s.index('        let synthetic = t')
    end=s.index('        let at = &folding.design.tokens[i].name;',start)
    s=s[:start]+'''        let value=&t.values[0];
        let inherited=flags&8!=0;
'''+s[end:]
    start=s.index('        let profile = profiled')
    end=s.index('            sink.push(LowerError {',start)
    s=s[:start]+'''        let value=strings[mapped[0] as usize].clone();
        let slices:Vec<_>=if flags&16!=0 {mapped.iter().map(|&i|strings[i as usize].clone()).collect()}else{Vec::new()};
        if flags==2 {
'''+s[end:]
    start=s.index('                let mut values = vec![e.value.clone()]')
    end=s.index('                (e.name.clone(), e.kind, values)',start)
    s=s[:start]+'''                let all:Vec<_>=std::iter::once(e.value.clone()).chain(e.slices.iter().cloned()).collect();
                let (ids,_,_)=super::design_packet::css_ids(&all,None);
                let mut indices=vec![0;ids.len()];
                let count=crate::ffi::cl_theme_measure_distinct(&ids,&mut indices).unwrap();
                let values=indices[..count as usize].iter().map(|&i|all[i as usize].clone()).collect();
'''+s[end:]
    start=s.index('        for e in entries.iter().filter(|e| !e.inherited)')
    end=s.index('                let slices: Vec<&str>',start)
    s=s[:start]+'''        for e in entries {
            let synthetic=self.synthetic.iter().any(|s|s.expr==e.name);
            let retained=!synthetic && !e.inherited && kind_code(e.kind).is_some() && self.retention.keeps(&folding.design,&e.name,e.role.as_deref(),e.kind);
            let code=crate::ffi::cl_theme_plan(e.kind as u32,e.inherited,synthetic,retained).unwrap();
            if let Ok(code)=u8::try_from(code) {
'''+s[end:]
    p.write_text(s)
    a=s.index('    use std::collections::{BTreeSet, HashMap, HashSet};')
    b=s.index('        // A `when` that holds',a)
    s=s[:a]+'''    let mut out=Vec::new();
    let (keys,rows,bytes)=super::design_packet::profile_rows(design);
    let mut result=vec![0;design.tokens.len()*2];
    let mut work=vec![0;keys as usize*2+result.len()];
    let count=crate::ffi::cl_theme_profiles(keys,&rows,&bytes,&mut work,&mut result).unwrap();
    assert_ne!(count,u32::MAX);
    let original:Vec<_>=design.tokens.iter().map(|t|t.value.value.trim().to_owned()).collect();
    let bad=super::design_packet::mentions(design,&result[..count as usize*2]);
    for pair in result[..count as usize*2].chunks_exact(2){
        let i=pair[0] as usize;
'''+s[b:]
    a=s.index('        let text = t.value.value.trim().to_string();',a)
    b=s.index('            let span = sink.span(origin, t.name.line, t.name.col);',a)
    s=s[:a]+'''        out.push(Profiled{name:t.name.value.clone(),value:original[pair[1] as usize].clone()});
        t.value.value="transparent".into();
    }
    for index in bad {
        let t=&design.tokens[index as usize];
        {
'''+s[b:]
    p.write_text(s)
    a=s.index('        // A `when` that holds')
    b=s.index('        let t = &mut design.tokens[i];',a)
    s=s[:a]+'''        let token=&design.tokens[i];
        if let Some((hit,message))=super::design_packet::profile_error(&token.name.value,&design.axes,&token.whens,false){
            let w=&token.whens[hit-1];
            let span=sink.span(origin,w.line,w.col);
            sink.push(LowerError{id:"lower-theme-value",message,span});
        }
'''+s[b:]
    a=s.index('                message: format!',s.index('    for index in bad {'))
    b=s.index('                span,',a)
    s=s[:a]+'''                message: super::design_packet::profile_error(&t.name.value,&[],&[],true).unwrap().1,
'''+s[b:]
    p.write_text(s)
