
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
            answer("batch",format!("cl_attributes_batch_case(names:{},schema:{},codes:{},pool:{},written:{written},expected:{})",
                lit(names.data),words(&schema),words(&codes),lit(&*l.b.plan().code),words(&expected)));
        }
    }
}

#[test]
fn targets() {
    use crate::tags::AttrTarget::*;
    let span=Span::default();
    for name in ["","width","flex","color","margin","opacity","aria-expanded","surface","click",
        "navigationKey","list-style","listStyle","resize","outline","dataTransfer","disabled","metadata","unknown-key"] {
        for value in [Expr::Str("none".into(),span),Expr::Str("solid".into(),span),Expr::Ident("x".into(),span),
            Expr::Ternary(Box::new(Expr::Bool(false,span)),Box::new(Expr::Str("none".into(),span)),
                Box::new(Expr::Str("solid".into(),span)),span)] {
            let (text,nodes,_)=crate::attribute_projection::project(&value);
            let mut payload=vec![];
            match crate::tags::attr_valued(name,&value) {
                None=>(),
                Some(Styles(ids))=>{payload.push(0);payload.extend(ids.iter().map(|id|*id as u8));}
                Some(Prop(id))=>{payload.push(1);payload.extend((id as u16).to_le_bytes());}
                Some(InvertedBoolProp(id))=>{payload.push(2);payload.extend((id as u16).to_le_bytes());}
                Some(Handler(event))=>{payload.push(3);payload.extend(event.as_bytes());}
                Some(Flex)=>payload.push(4), Some(Shorthand)=>payload.push(5),
                Some(Surface)=>payload.push(6),Some(MediaMetadata)=>payload.push(7),Some(DataTransfer)=>payload.push(8),
            }
            answer("targets",format!("cl_attributes_target_case(name:{},text:{},nodes:{},expected:{})",
                lit(name),lit(text),words(&nodes),lit(&payload)));
        }
    }
}

fn ordinary_rows(l:&mut Lowerer<'_>,scope:&contract_types::Scope) {
    use exact_plan::{BindingKind,asm::Asm,Stdlib};
    let span=Span::at(11,2,7,9);
    for written in [false,true] {
        for (name,value) in [("aria-expanded",Expr::Bool(true,span)),("opacity",Expr::Number(0.5,span)),
            ("navigationKey",Expr::Number(1.,span)),("id",Expr::Str("x".into(),span)),("aria-pressed",Expr::Bool(true,span))] {
            let a=Attr{name:name.into(),value,span,written};
            let mut rows=Vec::new();
            l.attr("view",None,&a,scope,0,&mut rows,&mut vec![],&mut None,None,&[]).unwrap();
            assert_eq!(rows.len(),1);
            let b=&rows[0];
            assert_eq!(b.written,written);
            let kind=u32::from(b.kind==BindingKind::Style);
            let id=b.id;
            let (offset,length)=(b.expr.offset,b.expr.len);
            answer("ordinary",format!("cl_attributes_ordinary_case(kind:{kind},id:{id},offset:{offset},length:{length},written:{written},pool:{})",lit(&*l.b.plan().code)));
            if kind==0 {
                let mut asm=Asm::new();
                let ty=crate::expr::compile(l,&mut asm,&a.value,scope,&mut 0).unwrap();
                let tag=match ty {Ty::Bool=>5,Ty::Number=>3,Ty::String=>4,_=>unreachable!()};
                let op=if b.expr==l.b.code(asm) {0}else{
                    let mut asm=Asm::new();
                    crate::expr::compile(l,&mut asm,&a.value,scope,&mut 0).unwrap();
                    asm.call(Stdlib::ToString);
                    assert_eq!(b.expr,l.b.code(asm));
                    1
                };
                answer("conversion",format!("cl_attrs_conversion(aria:{},text:false,key:{},ty:{tag})=={op}",
                    name=="aria-pressed",name=="navigationKey"));
            }
        }
    }
}

fn handler_literals(l:&mut Lowerer<'_>,scope:&contract_types::Scope) {
    let at=Span::at(52,1,1,1);
    let mut attr=attrs("press=?").pop().unwrap();
    let mut input=vec![Expr::Bool(false,at),Expr::Bool(true,at),Expr::None(at),
        Expr::Str("message".to_owned(),at),Expr::Str("".to_owned(),at)];
    for bits in [0,1,(-0.0f64).to_bits(),42f64.to_bits(),f64::INFINITY.to_bits(),0x7ff8_0000_0000_0001] {
        input.push(Expr::Number(f64::from_bits(bits),at));
    }
    // Keep the existing live regression and independently exercise a
    // fresh builder whose complete index can be observed through Code.
    for value in &input {
        attr.value=Expr::Call("moved".to_owned(),vec![value.clone(),Expr::None(at)],attr.span);
        let mut published=Vec::new();
        l.handler("button","press",None,&attr,scope,0,&mut published).unwrap();
        let code=published[0].2[0];
        let (tag,lo,hi)=match value {
            Expr::Str(s,_) => (1,l.b.str(s).0,0),
            Expr::Bool(b,_) => (3,u32::from(*b),0),
            Expr::None(_) => (4,0,0),
            Expr::Number(n,_) => (0,n.to_bits() as u32,(n.to_bits()>>32) as u32),
            _=>unreachable!(),
        };
        let start=code.offset as usize;
        let program=&l.b.plan().code[start..start+code.len as usize];
        answer("argument",format!("cl_attributes_argument(tag:{tag},lo:{lo},hi:{hi},offset:{},expected:{})",code.offset,lit(program)));
    }
    let old=std::mem::replace(&mut l.b,PlanBuilder::new(0,0));
    let mut index:Vec<u32>=Vec::new();
    for value in input.iter().chain(input.iter()) {
        let pool=lit(&*l.b.plan().code);
        let spans=words(&index);
        attr.value=Expr::Call("moved".to_owned(),vec![value.clone(),Expr::None(at)],attr.span);
        let mut published=Vec::new();
        l.handler("button","press",None,&attr,scope,0,&mut published).unwrap();
        let code=published[0].2[0];
        for c in &published[0].2 {
            if !index.chunks_exact(2).any(|p|p[0]==c.offset) { index.extend([c.offset,c.len]); }
        }
        let (tag,lo,hi)=match value {
            Expr::Str(s,_) => (1,l.b.str(s).0,0),
            Expr::Bool(b,_) => (3,u32::from(*b),0),
            Expr::None(_) => (4,0,0),
            Expr::Number(n,_) => (0,n.to_bits() as u32,(n.to_bits()>>32) as u32),
            _=>unreachable!(),
        };
        let start=code.offset as usize;
        let program=&l.b.plan().code[start..start+code.len as usize];
        answer("intern",format!("cl_attributes_intern(tag:{tag},lo:{lo},hi:{hi},pool:{pool},spans:{spans},offset:{},expected:{})",code.offset,lit(program)));
    }
    l.b=old;
}
