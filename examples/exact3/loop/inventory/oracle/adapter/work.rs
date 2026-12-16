    pub(crate) fn listing(
        &self, root:&std::path::Path, tree:&str, deadline:Option<std::time::Instant>
    ) -> Result<String,String> {
        let mut words=[0;12];
        let mut args=vec![0;tree.len()+32];
        let hit={
            let store=self.listings.borrow();
            let span=crate::inventory::lo_inventory_listing(tree.as_bytes(),&store.0,&store.1,&mut words,cfg!(debug_assertions),&mut args).unwrap();
            assert_ne!(span,u64::MAX-1);
            if span==u64::MAX { None } else {
                let start=(span>>32) as usize;
                Some(String::from_utf8(store.1[start..start+span as u32 as usize].to_vec()).unwrap())
            }
        };
        if let Some(result)=hit {return Ok(result)}
        self.add(|c|c.object_id_lookups+=words[2]);
        let argv:Vec<_>=std::str::from_utf8(&args).unwrap().split('\0').take(5).collect();
        let listing=self.capture(root,&argv,&[],deadline)?;
        let mut store=self.listings.borrow_mut();
        let (rows,data)=&mut *store;
        let count=rows.len()/2;
        let used=data.len();
        rows.resize(rows.len()+2,0);
        data.resize(used+tree.len()+listing.len(),0);
        assert!(crate::inventory::lo_inventory_store(tree.as_bytes(),listing.as_bytes(),rows,data,used.try_into().unwrap(),count.try_into().unwrap()).unwrap());
        Ok(listing)
    }
