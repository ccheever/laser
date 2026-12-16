        // The first portion of each loan holds declarations. A query
        // resolves to a declaration exactly when K returns an ID in
        // that prefix. Keep local and listed declarations distinct.
        let flags={
            let queries:Vec<_>=self.units.iter().enumerate().flat_map(|(i,u)|
                u.file.deferred.iter().map(move |d|(i,d.name.as_str()))).collect();
            let hits=|definitions:Vec<(usize,&str)>|{
                let keys:Vec<_>=definitions.iter().chain(&queries).map(|&(i,name)|
                    [i.to_be_bytes().as_slice(),name.as_bytes()].concat()).collect();
                let (ids,_)=key_rows(false,keys.iter().map(Vec::as_slice));
                ids[definitions.len()..].iter().map(|&id|(id as usize)<definitions.len()).collect::<Vec<_>>()
            };
            let own=hits(self.units.iter().enumerate().flat_map(|(i,u)|
                u.file.components.iter().flat_map(move |c|c.actions.iter().map(move |a|(i,a.name.as_str())))).collect());
            let mut listed=Vec::new();
            for &((host,component),ref parts) in &hosts {
                let actions=&self.units[host].file.components[component].actions;
                for part in parts {
                    listed.extend(actions.iter().map(|a|(part.unit,a.name.as_str())));
                }
            }
            (own,hits(listed))
        };
        let mut matches=flags.0.into_iter().zip(flags.1);
        for unit in &mut self.units {
            for d in std::mem::take(&mut unit.file.deferred) {
                let (own,component)=matches.next().unwrap();
                if cli_k::cli_member_deferred(own,d.in_block,component,d.if_action).unwrap(){
