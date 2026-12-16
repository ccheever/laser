    let chain:Vec<u64>=scopes.iter().map(|s|u64::from(s.id.0)|((s.use_id.is_some() as u64)<<32)).collect();
    let mut seen=vec![0;plan.derives.len()];
    let (mut out,mut todo)=(BTreeSet::new(),vec![(code,frames.len() as u32)]);
    while let Some((code,depth))=todo.pop() {
        let Ok(ins)=exact_plan::bytecode::instructions(plan.code(code)).collect::<Result<Vec<_>,_>>() else {continue};
        for i in ins {
            let request=k::ce_inspect_read(i.op as u8,i.args[0] as u32,depth,&mut seen).unwrap();
            let at=request as u32 as usize;
            match request>>32 {
                0=>(),
                1=>out.extend(plan.slots.get(at).map(|s|plan.str(s.name).to_string())),
                2=>out.extend(plan.resources.get(at).map(|s|plan.str(s.name).to_string())),
                3=>out.extend(plan.mutations.get(at).map(|s|plan.str(s.name).to_string())),
                4=>{
                    if let Some((_,body))=node.argument(at as u32) {
                        todo.push((body,k::ce_inspect_depth(&chain,true,0).unwrap()));
                    } else if let Some(d)=plan.derives.get(at) {
                        let owner=d.owner.map_or(u64::MAX,|id|u64::from(id.0));
                        todo.push((d.body,k::ce_inspect_depth(&chain,false,owner).unwrap()));
                    }
                }
                5=>if let Some(row)=frames.get(at){out.extend(row.iter().cloned())},
                _=>unreachable!()
            }
        }
    }
    out.into_iter().collect()
