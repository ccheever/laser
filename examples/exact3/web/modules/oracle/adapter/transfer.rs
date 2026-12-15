        let worlds=&mut plan.facts.worlds;
        let plain=worlds.names.len();
        let keys:Vec<String>=worlds.names.iter().cloned().chain(selected.iter().map(|(n,_)|n.to_string())).collect();
        let (data,ends)=crate::kw::table(keys.iter().map(String::as_str));
        let sites:Vec<u32>=selected.iter().map(|(_,b)|(b.site+1).try_into().unwrap()).collect();
        let mut rows=vec![0;keys.len()*3];
        let count=crate::kw::k::web_world_init(&data,&ends,plain.try_into().unwrap(),&sites,&mut rows).unwrap();
        let mut selected:Vec<_>=selected.into_iter().map(|(_,b)|Some(b)).collect();
        worlds.names.clear();
        for row in rows[..3*usize::try_from(count).unwrap()].chunks_exact(3) {
            let name=&keys[row[0] as usize];
            worlds.names.insert(name.clone());
            if row[1]!=0 {
                let b=selected[(row[1]-1) as usize].take().unwrap();
                if !b.options.is_empty(){worlds.options.insert((row[2]-1) as usize,b.options);}
                if let Some(expr)=b.scale{worlds.scales.insert(name.clone(),expr);}
                worlds.bundles.insert(name.clone(),b.delivery);
            }
        }
