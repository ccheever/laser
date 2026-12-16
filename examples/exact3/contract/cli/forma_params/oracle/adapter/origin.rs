            let code=packet.bytes(plan.read_code(plan.code(b.expr)).0);
            let name=packet.string(row.name());
            let state=match look {None=>0,Some("hover")=>1,_=>2};
            bindings.push(packet.tuple(&[code,name,i.try_into().unwrap(),state,parts,place]));
        }
    }
    let list=packet.list(&bindings);
    packet.put(7,list);
    let mut buf=vec![0;512];
    loop{
        let n=cli_k::cli_fp_plan_sites(&packet.0,&mut buf).unwrap();
        if n!=-1 {buf.truncate(n.try_into().unwrap());break}
        assert!(buf.len()<u32::MAX as usize);
        buf.resize(buf.len().saturating_mul(2).min(u32::MAX as usize),0)
    }
    let mut result:Vec<Value>=serde_json::from_slice(&buf).unwrap();
    for v in &mut result {
        let at=v.as_object_mut().unwrap().remove("place").unwrap().as_u64().unwrap() as usize;
        let node=v["site"].as_u64().unwrap() as usize;
        for k in ["file","line","col","end_col"] {v[k]=positions[at][k].clone()}
        v["component"]=map["nodes"][node]["component"].clone();
    }
    result
