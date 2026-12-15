        let owners = |handlers: bool| {
            let mut ids = Vec::new();
            let mut ends = Vec::new();
            for n in plan.nodes.iter() {
                if handlers {
                    ids.extend(n.handlers.iter().map(|h| h.0));
                } else {
                    ids.extend(n.bindings.iter().map(|b| b.0));
                }
                ends.push(u32::try_from(ids.len()).unwrap());
            }
            (ids,ends)
        };
        let mut tables = [None,None];
        self.refusals.iter().map(|((site,_,command), diagnostic)| {
            let mut d = diagnostic.clone();
            let mut index = [0u64];
            let kind = k::web_census_site(site.as_bytes(),&mut index).unwrap();
            let id = index[0] as usize;
            let node = match kind {
                1 => Some(id),
                2 | 3 => {
                    let (ids, ends) = tables[(kind-2) as usize].get_or_insert_with(|| owners(kind==3));
                    let hit = k::web_census_owner(index[0],ids,ends).unwrap();
                    assert!(hit>=-1);
                    usize::try_from(hit).ok()
                }
                0 | 4 | 5 => None,
                _ => unreachable!(),
            };
            let command_range = command.filter(|_| d.range.is_none()).and_then(|(action,pc)| crate::provenance::command(map,action,pc,app));
            let mut binding_range = None;
            if kind==2 && id<plan.bindings.len() {
                let b = plan.binding(exact_plan::BindingsId(id.try_into().unwrap()));
                let style = b.kind==exact_plan::BindingKind::Style;
                let fallback = match b.kind {
                    exact_plan::BindingKind::Style => exact_kernel_style::StyleId::from_bit(u32::from(b.id))
                        .map(|s| s.name().replace('_', "-")),
                    exact_plan::BindingKind::Prop => exact_kernel_style::PropId::from_wire(b.id)
                        .map(|p| p.name().to_owned()),
                };
                let authored = node.and_then(|n| crate::provenance::binding(map,n,&b,app));
                let name = if let Some((name,range)) = authored {
                    binding_range = Some(range);
                    Some(name)
                } else { fallback.as_deref() };
                if let Some(name) = name {
                    let mut dst = vec![0; name.len()+site.len()+16];
                    let n = k::web_census_label(style,name.as_bytes(),site.as_bytes(),&mut dst).unwrap();
                    d.actual = Some(String::from_utf8(dst[..usize::try_from(n).unwrap()].to_vec()).unwrap());
                }
                let resource = style && active::walk(plan,vec![b.expr]).iter().any(|i| i.op==exact_plan::Opcode::LoadResource);
                if k::web_census_hint(style,resource,d.message.as_bytes()).unwrap() {
                    d.fixes.push(exact_diag::Fix::command(
                        "Move style values out of `app.ts`/resources into a Contract `derive` with literal arms or theme tokens",
                        exact_diag::Applicability::None,
                        ["exact","--static-web","build","APP","--out","DIRECTORY"],
                    ));
                }
            }
            let prior = d.range.is_some() || command_range.is_some() || binding_range.is_some();
            let node_range = node.filter(|_| !prior).and_then(|n| crate::provenance::range(map,n,app).ok());
            let declaration = match kind {
                _ if prior || node_range.is_some() => None,
                4 => plan.mutations[id].then.map(|a| plan.action(a).name),
                5 => Some(plan.slots[id].name),
                _ => None,
            }.and_then(|name| crate::provenance::declared(map,plan.str(name),app).ok().flatten());
            d.range = match k::web_census_diagnostics(d.range.is_some(),command_range.is_some(),
                binding_range.is_some(),node_range.is_some(),declaration.is_some()).unwrap() {
                0 => None,
                1 => d.range,
                2 => command_range,
                3 => binding_range,
                4 => node_range,
                5 => declaration,
                _ => unreachable!(),
            };
            d
        }).collect()
