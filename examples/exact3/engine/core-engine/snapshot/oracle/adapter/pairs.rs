        let mut strings = vec![String::new()];
        let mut handles = HashMap::new();
        let mut intern = |v:&str| {
            *handles.entry(v.to_owned()).or_insert_with(|| {
                strings.push(v.to_owned());
                (strings.len()-1) as u32
            })
        };
        let mut keys = HashMap::new();
        let mut key_id = |k:Vec<String>| {
            let next = keys.len() as u32;
            *keys.entry(k).or_insert(next)
        };
        let mut core_data = vec![];
        for ((site,path),nodes) in core_entries {
            let group = key_id(path);
            for (node,slot) in nodes {
                let row = reader.get(slot);
                let value = row.as_ref().and_then(|r|
                    r.properties.owned(exact_core::scene_delta::StringProperty::Value)
                        .ok().flatten()).map_or(0,|v|intern(&v));
                let text = row.and_then(|r|r.text.try_string().ok())
                    .filter(|s|!s.is_empty()).map_or(0,|s|intern(&s));
                core_data.extend([node,site,group,value,text]);
            }
        }
        let mut view_data = vec![];
        for ((site,path),views) in snap_entries {
            let group = key_id(path);
            for id in views {
                let text = tree.node(id).map_or(0, |n|
                    n.props.str(exact_kernel_style::PropId::Text).map_or(0,&mut intern));
                view_data.extend([id,site,group,text]);
            }
        }
        let mut claimed = vec![0;view_data.len()/4];
        let mut pairs = vec![0;view_data.len()];
        let count = snapshot_abi::snapshot::ce_style_snapshot(
            &core_data,&view_data,&mut claimed,&mut pairs).unwrap();
        assert!(count>=0);
        for pair in pairs[..4*count as usize].chunks_exact(4) {
            let (node,id) = (pair[0],pair[1]);
            core_to_kernel.insert(node,id);
            kernel_to_core.insert(id,node);
            for (prop, handle) in [(exact_kernel_style::PropId::Value,pair[2]),
                                   (exact_kernel_style::PropId::Text,pair[3])] {
                if handle != 0 {
                    live_overrides.push(Op::SetProp{
                        id, prop,
                        value:exact_kernel_style::PropValue::Str(strings[handle as usize].clone().into()),
                    });
                }
            }
        }
