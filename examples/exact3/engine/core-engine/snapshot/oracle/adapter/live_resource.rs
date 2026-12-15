            let live=session.resource_snapshot(name);
            let (pending,current,failed)=live.as_ref().map_or((false,false,false),
                |(p,_,c,_,f)| (*p,*c,f.is_some()));
            let settled=live.is_some() && session.resource_settled_value(name).is_some();
            let select=|placeholder| snapshot_abi::snapshot::ce_snapshot_live_resource(
                live.is_some(),settled,failed,pending,current,r.initial.len!=0,
                source==exact_plan_analysis::viewport::SOURCE,placeholder).unwrap();
            let mut flags=select(false);
            let mut failure=None;
            let value=match flags&3 {
                0=>{
                    let (_,_,_,v,f)=live.unwrap();
                    failure=f;
                    Some(v)
                }
                1=>Value::from_bytes(authored.bytes(r.initial)).ok(),
                2=>viewport_record(&authored,r.ty,viewport),
                _=>{
                    let value=exact_plan_analysis::resource_placeholder(&authored,r,&resources,false);
                    flags=select(value.is_some());
                    value
                }
            };
            resources.push(value);
            resource_is_placeholder.push(flags&4!=0);
            pending_resources.push(flags&8!=0);
            current_resources.push(flags&16!=0);
            failed_resources.push(failure);
        }
