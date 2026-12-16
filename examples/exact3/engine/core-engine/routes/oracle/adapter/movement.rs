        let session=self.session.as_ref().expect("a booted session");
        let core=session.style_reader();
        let reader=core.reader();
        #[cfg(exact_native)]
        let native=(self.view.sites.dialogs,self.view.sites.navigation);
        #[cfg(not(exact_native))]
        let native=(false,false);
        let change=core.pending_change();
        if k::ce_routes_whole(native.0,native.1,self.view.status.recovering(),change.is_some(),self.view.last.is_some()).unwrap(){
            return vec![reader.epoch()];
        }
        let change=change.unwrap();
        let last=self.view.last.as_ref().unwrap();
        let held=|id| {
            let number=self.view.numbers.held(id)?;
            Some((last.keyed.nodes.get(&number).map(|p|p.0),last.keyed.backs.contains(&number)))
        };
        let back=|row:&TextNode|row.properties.string(StringProperty::NavigationBack).is_some();
        let mut rows=Vec::new();
        let created=change.created.iter().filter_map(|id|reader.get(*id));
        for (row,(old,prior)) in created.map(|r|(r,(None,false))).chain(
            change.updated.iter().map(|r|(r.clone(),held(r.id).unwrap_or_default()))){
            let text=row.properties.owned(StringProperty::NavigationKey).ok().flatten().unwrap_or_default();
            let mut backs=Vec::new();
            if let Some(p)=row.layout.and_then(|l|l.parent){
                reader.ancestor(p,|id|{
                    backs.push(reader.get(id).is_some_and(|r|back(&r)) as u8);
                    false
                });
            }
            let mut key=[0];
            let has=k::ce_routes_mounted_key(text.as_bytes(),&backs,&mut key).unwrap();
            rows.extend([number(row.id),has as u64,key[0],back(&row) as u64,
                old.is_some() as u64,old.unwrap_or_default(),prior as u64,0]);
        }
        for id in change.removed {
            let (old,prior)=held(id).unwrap_or_default();
            rows.extend([number(id),0,0,0,old.is_some() as u64,old.unwrap_or_default(),prior as u64,1]);
        }
        let keys:Vec<_>=last.keyed.by_key.iter().flat_map(|(key,nodes)|
            core::iter::repeat_n(*key,nodes.len())).collect();
        let mut result=vec![0;1+rows.len()/8*3];
        let count=k::ce_routes_moved(reader.epoch(),&rows,&keys,!change.parents.is_empty(),&mut result).unwrap();
        assert!(count as usize<=result.len());
        result.truncate(count as usize);
        result
