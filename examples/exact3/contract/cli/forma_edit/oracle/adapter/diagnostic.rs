            let mut data=vec![];
            let mut id=|s:&str|{
                let p=u32::try_from(data.len()).unwrap();
                crate::fe_packet::put(&mut data,s);
                p
            };
            let mut rows=vec![];
            let mut ours=vec![];
            for (_,op) in ops {
                if op.ids[1]!=0 {
                    ours.extend([id(op.declared().1),id(&op.text[op.ids[5] as usize])]);
                }
            }
            for e in &all {
                let file=e.file.as_deref().map_or_else(String::new,|f|contract::forma_uses::shown(f,dir));
                rows.extend([id(e.pass),id(&e.id),id(&e.message),id(&file),e.span.line,e.span.col,e.span.end_col]);
            }
            let mut dst=vec![0;5*all.len()+1];
            let n=crate::fe::cli_fe_diagnostics(&data,&rows,&ours,&mut dst).unwrap();
            assert_eq!(n,dst.len() as i64);
            let get=|p:u32|crate::fe_packet::Reader(&data[p as usize..]).string();
            let mut refused=json!({"message":"refused","diagnostics":dst[1..].chunks_exact(5).map(|e|json!({
                "file":get(e[0]),"id":get(e[1]),"message":get(e[2]),"line":e[3],"col":e[4]
            })).collect::<Vec<_>>()});
            if dst[0]==1 {
                refused["hint"]=json!("a param is added or removed with the set-row that starts or stops reading it, in the same transaction (LLP 1122 D6)");
            }
