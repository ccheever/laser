        let snapshot=self.style_snapshot().ok();
        let live:Vec<_>=snapshot.as_ref().map(|snap|snap.active_regions().iter()
            .map(|&(region,arm,caller)|k::CeActiveRegion{
                region:region.0,arm:arm as u64,present:caller.is_some() as u32,caller:caller.map_or(0,|v|v.0)
            }).collect()).unwrap_or_default();
        let mut files=InspectPaths::default();
        let mut out=Vec::new();
        let names:Vec<_>=plan.slots.iter().map(|s|plan.str(s.name))
            .chain(plan.resources.iter().map(|s|plan.str(s.name)))
            .chain(plan.mutations.iter().map(|s|plan.str(s.name))).collect();
        let mut text=Vec::new();
        let ends:Vec<_>=names.iter().map(|s|{
            text.extend_from_slice(s.as_bytes());
            text.len().try_into().unwrap()
        }).collect();
        let span=|body:exact_plan::Code| k::CeSpan{first:body.offset,count:body.len};
        let mut order=vec![0;ends.len()];
        let mut chosen=vec![0;ends.len()];
        let mut seen=vec![0;plan.derives.len()];
        let mut jobs=vec![k::CeInspectJob::default();seen.len()+1];
        let mut paths=vec![0;ends.len()];
        for node in declared {
            let scopes:Vec<_>=node.arms().iter().map(|s|{
                let region=plan.arm(s.id).region;
                let r=plan.region(region);
                k::CeInspectScope{
                    id:s.id.0,arms:k::CeSpan{first:r.arms.start,count:r.arms.len},region:region.0,
                    present:s.use_id.is_some() as u32,caller:s.use_id.map_or(0,|v|v.0),
                    kind:r.kind as u8,subject:span(r.subject),
                }
            }).collect();
            let derives:Vec<_>=plan.derives.iter().enumerate().map(|(i,d)|{
                let argument=node.argument(i.try_into().unwrap());
                k::CeInspectDerive{body:span(d.body),owner:d.owner.map_or(u64::MAX,|v|v.0.into()),
                    present:argument.is_some() as u32,argument:argument.map(|(_,v)|span(v)).unwrap_or_default()}
            }).collect();
            let mut chain=vec![0;scopes.len()];
            let mut frames=vec![k::CeSpan::default();scopes.len()];
            let reply=loop {
                let r=k::ce_inspect_exclusion(&self.shell,snapshot.is_some(),&plan.code,&scopes,&live,&derives,plan.slots.len().try_into().unwrap(),
                    plan.resources.len().try_into().unwrap(),&text,&ends,&mut order,&mut chosen,&mut seen,
                    &mut jobs,&mut chain,&mut frames,&mut paths).unwrap();
                if r.status!=1 {break r}
                let next=paths.len().saturating_mul(2).clamp(4,u32::MAX as usize);
                assert!(next>paths.len());
                paths.resize(next,0);
            };
            let (kind,now)=match reply.status {
                0=>continue,
                2=>("condition","false"),3=>("condition","true"),
                4=>("list","empty"),5=>("match","none"),6=>("match","some"),
                _=>unreachable!(),
            };
            let region=scopes[reply.scope as usize].region;
            let at=reply.reads.first as usize;
            let reads=paths[at..at+reply.reads.count as usize].iter()
                .map(|&i|names[order[i as usize] as usize].to_owned()).collect();
