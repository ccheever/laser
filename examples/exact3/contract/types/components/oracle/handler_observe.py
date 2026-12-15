def observe(src):
    path=src/"component.rs"
    s=path.read_text()
    lo=s.index("pub(crate) fn refine_element_handlers(")
    hi=s.index("fn refine_each(",lo)
    pre,body,post=s[:lo],s[lo:hi],s[hi:]
    def patch(a,b):
        nonlocal body
        assert body.count(a)==1,a
        body=body.replace(a,b)
    patch('    for a in attrs {','''    log::control(tag,attrs,bound_type);
    for a in attrs {''')
    patch('return err(\n                "type-handler-event",','let result=err(\n                "type-handler-event",')
    patch('                a.span,\n            );','''                a.span,
            );log::dispatch(tag,a,names,ct,1,&result.as_ref().unwrap_err().message);return result;''')
    patch('_ => continue,','_ => {log::dispatch(tag,a,names,ct,0,"");continue},')
    patch('for (i, arg) in args.iter().enumerate() {','''let mut inferred=0;
                for (i, arg) in args.iter().enumerate() {''')
    patch('if i < ct.actions[ai].len() {','if i < ct.actions[ai].len() {inferred+=1;')
    patch('if bound_type\n','log::dispatch(tag,a,names,ct,2+inferred,"");if bound_type\n')
    patch('return err(\n                        "type-cannot-infer",','let refused=err(\n                        "type-cannot-infer",')
    patch('                            .map_or(a.span, |t| t.span),\n                    );','''                            .map_or(a.span, |t| t.span),
                    );
                    log::payload(a,name,tag,attrs,&ct.actions[ai],args.len(),bound_type,miscounted.iter().any(|(i,_)|*i==ai),1,&refused.as_ref().unwrap_err().message,&[]);
                    return refused;''')
    patch('if let Some(record) = crate::event_record(event) {','''let ordinary=payload.len();
                if let Some(record) = crate::event_record(event) {''')
    patch('if !counted && !unknown','''let prior=miscounted.iter().any(|(i,_)|*i==ai);
                let mut arity=if counted{3}else{2};
                if !counted && !unknown''')
    patch('miscounted.push((ai,','arity=4;miscounted.push((ai,')
    patch('for (offset, ty) in payload.into_iter().enumerate() {','''let mut bytes=(start as u32).to_le_bytes().to_vec();
                for (offset,ty)in payload.iter().enumerate(){
                    if args.len()<ct.actions[ai].len() && start+offset<ct.actions[ai].len(){
                        bytes.push(if offset==ordinary{17}else{input::payload_ty(ty)})
                    }
                }
                log::payload(a,name,tag,attrs,&ct.actions[ai],args.len(),bound_type,prior,arity,"",&bytes);
                for (offset, ty) in payload.into_iter().enumerate() {''')
    patch('let Some(unified) = declared.unify(&ty).filter','''let p=input::unify(&declared,c.actions[ai].params[last].ty.is_some(),&ty,counted,payload_control,&c.actions[ai].name);
                        let outcome=|op,msg:&str|record("unify",&p,&c.actions[ai].params[last].name,&ty.to_string(),&declared.to_string(),&format!("{}{}",c.actions[ai].name,a.name),op,msg.as_bytes());
                        let Some(unified) = declared.unify(&ty).filter''')
    patch('if !counted {\n                                continue;', 'if !counted {outcome(0,"");continue;')
    patch('return err(\n                                "type-handler-payload",','let refused=err(\n                                "type-handler-payload",')
    patch('                                a.span,\n                            );','''                                a.span,
                            );outcome(2,&refused.as_ref().unwrap_err().message);return refused;''')
    patch('ct.actions[ai][last] = if bounded','outcome(if bounded{0}else{1},"");ct.actions[ai][last] = if bounded')
    patch('            }\n        }\n    }\n    Ok(())','''            }else{log::dispatch(tag,a,names,ct,0,"")}
        }else{log::dispatch(tag,a,names,ct,0,"")}
    }
    Ok(())''')
    path.write_text(pre+body+post)
    s=path.read_text()
    i=s.index("let constrained = ct.actions[ai][i].contains_enum()")
    j=s.index("log::dispatch(tag,a,names,ct,2+inferred",i)
    body=s[i:j].replace("if constrained\n",'''let existing=&ct.actions[ai][i];
                        let accepted=checks::accepts_expr(existing,arg,&t,scope,shapes);
                        let flags=input::constraint(existing,c.actions[ai].params[i].ty.is_some(),accepted,existing.unify(&t).is_some());
                        let actual=existing.to_string();
                        let rejected=super::enums::rejection(existing,arg);
                        let reply=|code,msg:&str|record("control",&flags,shown(name),&actual,&t.to_string(),&rejected,code,msg.as_bytes());
                        if constrained
''').replace("return err(","let failure=err(").replace("                            );","                            );reply(1,&failure.as_ref().unwrap_err().message);return failure;")
    body=body.replace("if constrained {","if constrained {reply(0,\"\");")
    body=body.replace("ct.actions[ai][i] = u;\n                        }","reply(2,\"\");ct.actions[ai][i] = u;\n                        }else{reply(0,\"\")}")
    path.write_text(s[:i]+body+s[j:])
