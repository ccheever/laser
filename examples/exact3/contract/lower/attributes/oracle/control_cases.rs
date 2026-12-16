
fn control_guards(l: &mut Lowerer<'_>, scope: &contract_types::Scope) {
    for (tag, control, name, value) in [
        ("view", None, "::placeholder color", "red"),
        ("input", None, "::placeholder color", "red"),
        ("input", Some("checkbox"), "::placeholder color", "red"),
        ("input", Some(""), "::placeholder color", "red"),
        ("input", Some("field"), "::placeholder color", "red"),
        ("textarea", None, "::placeholder color", "red"),
        ("view", None, "text-box-trim", "none"),
        ("view", None, "text-box", "normal"),
        ("text", None, "text-box-trim", "none"),
    ] {
        let span=Span::at(3,4,5,6);
        let a=Attr{name:name.into(),value:Expr::Str(value.into(),span),span,written:true};
        let error=l.attr(tag,control,&a,scope,0,&mut Vec::new(),&mut Vec::new(),&mut None,None,&[]).err();
        if let Some(e)=&error {
            assert_eq!(e.span,span);
            assert_eq!(e.id,"lower-attr-tag","{} {:?}",name,e.message);
        }
        answer("control",format!("cl_attributes_control_case(tag:{},name:{},control:{},present:{},expected:{})",
            lit(tag),lit(name),lit(control.unwrap_or("")),control.is_some(),diag(error)));
    }
}

fn transfer_prefix(l: &mut Lowerer<'_>, scope: &contract_types::Scope) {
    let span=Span::at(44,1,1,1);
    let list=Expr::List(vec![Expr::Str("item".into(),span)],span);
    let text=Expr::Str("plain".into(),span);
    for keys in [
        vec![("files",&list),("names",&list)],
        vec![("text",&text),("pictures",&list),("html",&text)],
        vec![("text",&text),("files",&text),("unknown",&text)],
        vec![("text",&text),("unknown",&text),("files",&text)],
    ] {
        for written in [false,true] {
            let fields=keys.iter().enumerate().map(|(i,(key,v))|
                Expr::NamedArg((*key).into(),Box::new((*v).clone()),Span::at(u32::try_from(i).unwrap()+1,1,1,1))).collect();
            let a=Attr{name:"dataTransfer".into(),value:Expr::Call("DataTransfer".into(),fields,span),span,written};
            let mut rows=Vec::new();
            let error=l.attr("view",None,&a,scope,0,&mut rows,&mut Vec::new(),&mut None,None,&[]).err();
            if keys.iter().any(|(s,_)|*s=="unknown") {
                assert_eq!(rows.len(),1);
                let error=error.unwrap();
                assert_eq!(error.span.line,2);
                assert_eq!(error.id,if keys[1].0=="files" {"lower-attr-type"}else{"lower-attr-value"});
            } else {
                assert!(error.is_none());
                assert_eq!(rows.len(),keys.len());
            }
            let mut names=Stream::new();
            for (key,_) in &keys { names.push(key,&text); }
            let mut expected=Vec::new();
            let mut codes=Vec::new();
            for (i,b) in rows.iter().enumerate(){
                assert_eq!(b.written,written);
                assert_eq!(b.kind,exact_plan::BindingKind::Prop);
                let name=crate::vocab::TRANSFER_FIELDS.iter().find(|(_,id)|*id as u16==b.id).unwrap().0;
                assert_eq!(name,keys[i].0);
                codes.extend([b.expr.offset,b.expr.len]);
                expected.extend([0,u32::from(b.id),b.expr.offset,b.expr.len,u32::from(b.written)]);
            }
            let schema=crate::vocab::TRANSFER_FIELDS.map(|(_,id)|id as u32);
            answer("batch",format!("cl_attributes_batch_case(names:{},schema:{},codes:{},written:{written},expected:{})",
                lit(names.data),words(&schema),words(&codes),words(&expected)));
        }
    }
}
