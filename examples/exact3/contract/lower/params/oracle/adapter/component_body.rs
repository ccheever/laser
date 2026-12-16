    let mut bad=Vec::new();
    let mut scope=Vec::new();
    let mut apply=|s:&mut String,at:At| {
        let edge=at.value as u32 | ((at.quoted as u32)<<1);
        let (value,issues)=component_leaf(&identity,&c.name,&declared,s,cl_ffi::flags(at.glued,at.quote),edge);
        *s=value;
        let (target,id)=if at.value {(&mut bad,"forma-param-unknown")} else {(&mut scope,"forma-param-scope")};
        target.extend(issues.into_iter().map(|message|LowerError{id,message,span:at.span}));
    };
    view(&mut c.view,&mut |e,value|texts(e,value,&mut apply));
    for p in &mut c.params.list {
        apply(&mut p.default,At{span:p.default_span,..PLAIN});
        for a in p.attrs.iter_mut().filter(|a|a.name=="options"){
            if let contract_syntax::params::ParamValue::Str(s)=&mut a.value{
                apply(s,At{span:a.span,..PLAIN});
            }
        }
    }
    errors.extend(bad);
