        let mut rows=vec![];
        for (checked,t) in f.tokens.iter().zip(&f.design.tokens){
            let src=source(f,t,&c.modes,c.dark);
            let v=checked.values.get(c.tuple);
            let raw=if checked.kind==crate::Kind::Color{
                let Some(folded)=v.and_then(crate::Value::color) else{continue};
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
            if !msg.is_empty(){errors.push(Diagnostic::new("forma-export",msg,t.name.line,t.name.col))}
            if keep!=0{
                let mut at=out.len()-r.0.len();
                rows.push((checked.name.as_str(),crate::import::json_at(&out,&mut at)));
            }
        }
        let err=refs::receive(|dst|laser_forma::forma_export_complete(c.name.as_bytes(),rows.len() as u32,f.tokens.len() as u32,dst).unwrap());
        if !err.is_empty(){errors.push(Diagnostic::new("forma-export",String::from_utf8(err).unwrap(),1,1))}
        map.insert(c.name.clone(),tree(rows)?);
    }
