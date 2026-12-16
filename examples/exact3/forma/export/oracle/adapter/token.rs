    let mut job=[0;5];
    let mut reply=0;
    let mut rows=vec![];
    loop{
        let action=laser_forma::forma_export_walk(u32::try_from(contexts.len()).unwrap(),u32::try_from(f.tokens.len()).unwrap(),reply,&mut job).unwrap();
        match action{3=>break,4=>return Err(errors),1|2=>{},_=>unreachable!()}
        let c=&contexts[job[0] as usize];
        if action==1{
            let checked=&f.tokens[job[1] as usize];
            let t=&f.design.tokens[job[1] as usize];
            let src=source(f,t,&c.modes,c.dark);
            let v=checked.values.get(c.tuple);
            let raw=if checked.kind==crate::Kind::Color{
                let Some(folded)=v.and_then(crate::Value::color) else{reply=1;continue};
                match side(folded,c.dark,vocab){
                    Some((half,note))=>{
                        let (value,loss)=colour_json(half);
                        let valid=loss||reads_as(&value,half);
                        json!([checked.name,c.name,src,half.css(),"color",value,{},checked.role,note,loss,valid])
                    },
                    None=>json!([checked.name,c.name,src,"","color",null,{},null,null,false,false]),
                }
            }else{
                match v.and_then(|v|crate::export_kinds::written(v,c.dark,vocab)){
                    Some(w)=>json!([checked.name,c.name,src,v.unwrap().css(),w.ty,w.value,w.exact,null,null,false,true]),
                    None=>json!([checked.name,c.name,src,"",null,null,{},null,null,false,false])
                }
            };
            let raw=refs::tape(&raw);
            let out=refs::receive(|dst|laser_forma::forma_export_token(&raw,dst).unwrap());
            let mut r=crate::View(&out);
            let keep=r.word();
            let msg=r.text();
            reply=1+keep+2*u32::from(!msg.is_empty());
            if !msg.is_empty(){errors.push(Diagnostic::new("forma-export",msg,t.name.line,t.name.col))}
            if keep!=0{
                let mut at=out.len()-r.0.len();
                rows.push((checked.name.as_str(),crate::import::json_at(&out,&mut at)));
            }
            continue
        }
        let err=refs::receive(|dst|laser_forma::forma_export_complete(c.name.as_bytes(),job[2],u32::try_from(f.tokens.len()).unwrap(),dst).unwrap());
        if !err.is_empty(){errors.push(Diagnostic::new("forma-export",String::from_utf8(err).unwrap(),1,1))}
        map.insert(c.name.clone(),tree(std::mem::take(&mut rows))?);
        reply=5;
    }
