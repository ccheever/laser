            let refusal=|status| {
                let mut reason=[0;128];
                let n=k::web_data_literal_reason(status,&mut reason).unwrap();
                let reason=std::str::from_utf8(&reason[..usize::try_from(n).unwrap()]).unwrap();
                if k::web_data_literal_carrier(status).unwrap(){carrier(reason)}else{ineligible(reason)}
            };
            let mut sources=Vec::new();
            let mut sizes=Vec::new();
            for row in &plan.resources {
                let bytes=plan.str(row.source).as_bytes();
                sizes.push(bytes.len() as u32);
                sources.extend_from_slice(bytes);
            }
            let status=k::web_data_literal_owners(name.as_bytes(),&sources,&sizes).unwrap();
            if status!=0 {return Err(refusal(status))}
            let mut literals=Vec::with_capacity(plan.resources.len());
            for row in &plan.resources {
                let status=k::web_data_literal_signature(fixed_lifetime(row),
                    plan.type_(row.ty).kind==TypeKind::Number,row.args.len).unwrap();
                if status!=0 {return Err(refusal(status))}
                let id=row.args.iter().next().unwrap();
                let text=match lowering::lower(&plan,plan.arg(id).expr).map(|body|body.value) {
                    Ok(lowering::Expr::Text(text))=>Some(text),
                    _=>None
                };
                let status=k::web_data_literal_argument(text.is_some(),text.as_ref().map_or(0,|s|s.len() as u64)).unwrap();
                if status!=0 {return Err(refusal(status))}
                literals.push(Value::str(&text.unwrap()));
            }
            let reads=resource_steps(compiled).map_err(|reason|ineligible(&reason))?;
            let ops:Vec<_>=reads.iter().map(|step|step.op as u8).collect();
            let status=k::web_data_literal_reads(&ops).unwrap();
            if status!=0 {return Err(refusal(status))}
