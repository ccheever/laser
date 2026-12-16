        let mut entries = index::PositionMap::default();
        for (i,(id,k)) in patch.kept.iter().enumerate() {
            if k.is_some(){entries.insert(id,i);}
        }
        let source = |code:u64| {
            let code=code.checked_sub(1).unwrap();
            if code>>32==0 {Source::Kept(code as usize)}else{Source::Patch(u32::try_from(code & 0xffff_ffff).unwrap() as usize)}
        };
        let moved = |sources,room| Moves::Moved {
            before: Vec::with_capacity(self.kept.len()),
            after: Vec::with_capacity(room),
            sources,
        };
        if let Some(order) = &patch.order {
            let mut at=index::PositionMap::default();
            let sources=order.iter().enumerate().map(|(i,id)|{
                at.insert(id,i);
                source(abi::cp_rows_source(self.at.get(id).map_or(u32::MAX,|i|u32::try_from(i).unwrap()),
                    entries.get(id).map_or(u32::MAX,|i|u32::try_from(i).unwrap())).unwrap())
            }).collect();
            return Some(Order{at,duplicates:order.iter().any(|id|abi::cp_rows_numbered(id.as_bytes()).unwrap()),
                moves:moved(sources,order.len())});
        }
        let runs = patch.runs.as_ref()?.view();
        let (old,new)=(self.kept.len(),runs.len);
        let triples=&runs.triples;
        let mut info=[0;2];
        assert_eq!(abi::cp_rows_prepare_install(false,true,old as u64,self.kept.capacity() as u64,
            new as u64,runs.inserted().len() as u64,&triples,&mut info).unwrap(),0);
        let mut at=self.at.clone();
        for (id,k) in &patch.kept {
            if k.is_none(){at.remove(id);}
        }
        let moves = if info[0]==2 {
            for k in &self.kept[new..] {at.remove(&k.identity);}
            Moves::Truncated(new)
        }else{
            let fresh:Vec<_>=runs.inserted().flat_map(|(i,id)|{
                at.insert(id,i);
                [i as u64,entries.indexed(id) as u64]
            }).collect();
            let (offset,input,overrides)=if info[0]==1 {
                (old,&[][..],Vec::new())
            }else{
                (0,&triples[..],self.kept.iter().map(|k|entries.get(&k.identity).map_or(u32::MAX,|i|u32::try_from(i).unwrap())).collect())
            };
            let mut codes=vec![0;new-offset];
            let mut positions=vec![0;codes.len()];
            assert!(abi::cp_rows_transfers(offset as u64,input,&overrides,&fresh,&mut codes,&mut positions).unwrap());
            for (i,word) in positions.into_iter().enumerate(){
                if let Some(old)=word.checked_sub(1){at.insert(&self.kept[old as usize].identity,i);}
            }
            if info[0]==1 {
                Moves::Appended(codes.into_iter().map(|x|u32::try_from((x-1) & 0xffff_ffff).unwrap() as usize).collect())
            }else{
                moved(codes.into_iter().map(source).collect(),info[1] as usize)
            }
        };
