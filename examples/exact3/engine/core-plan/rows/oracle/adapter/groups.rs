        let ids=self.identities(Some(patch));
        let mut bytes=Vec::new();
        let mut ends=Vec::new();
        for id in &ids {
            bytes.extend_from_slice(self.address(id).as_bytes());
            ends.push(u32::try_from(bytes.len()).unwrap());
        }
        let mut replaced=index::PositionMap::default();
        for (i,(id,_)) in patch.kept.iter().enumerate(){replaced.insert(id,i);}
        let mut names=index::PositionMap::default();
        let mut facts=Vec::new();
        for (i,site) in sites.iter().enumerate() {
            names.insert(site,i);
        }
        for site in sites {
            let Some(o)=abi::cp_rows_holding(&bytes,&ends,site.as_bytes()).unwrap().checked_sub(1) else {
                return Ok(false);
            };
            let id=ids[o as usize];
            let fresh=replaced.get(id).is_some();
            let children:Vec<_>=self.get(id).into_iter().flat_map(|k|&k.nested)
                .map(|n|u8::from(abi::cp_rows_under(n.rows.path.as_bytes(),site.as_bytes(),58).unwrap())).collect();
            let child=abi::cp_rows_remake_at(true,fresh,&children).unwrap().checked_sub(1).unwrap();
            facts.extend([o,u32::try_from(child).unwrap(),u32::try_from(names.indexed(site)).unwrap()]);
        }
        let mut order=vec![0;2+4*sites.len()];
        let length=abi::cp_rows_groups(&facts,&mut order).unwrap() as usize;
        assert!(length>=2);
        let mut cursor=order[2..length].iter().copied();
        let own:Vec<_>=cursor.by_ref().take(order[0] as usize).map(|i|ids[i as usize].to_owned()).collect();
        let inner:Vec<_>=(0..order[1]).map(|_|{
            let id=ids[cursor.next().unwrap() as usize].to_owned();
            let k=cursor.next().unwrap() as usize;
            let n=cursor.next().unwrap() as usize;
            let subs:Vec<_>=cursor.by_ref().take(n).map(|j|sites[j as usize].clone()).collect();
            (id,k,subs)
        }).collect();
