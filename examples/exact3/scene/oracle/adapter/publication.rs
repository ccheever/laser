    fn published(&self, r:&Revision, removed:&[u64], drawing:bool)->Refused<(bool,u64)> {
        let old=&self.header;
        let h=&r.header;
        let headers=[old.session,old.generation as u64,old.revision,old.roots as u64,
                     h.session,h.generation as u64,h.revision,h.roots as u64,h.whole as u64,
                     h.schema as u64,h.base,h.tables,r.size() as u64,core::mem::size_of::<Header>() as u64];
        let mut mask=[0];
        let mut msg=[0;256];
        let result=scene_k::ffi::scene_publication(&headers,SCHEMA,Table::SPELLINGS.as_bytes(),
            &self.roots,&r.children,removed,drawing,&mut mask,&mut msg).unwrap();
        let kind=Self::publication_result(result,&msg)?;
        Ok((kind==1,mask[0]))
    }

    fn publication_result(status:i64,msg:&[u8])->Refused<usize>{
        assert_ne!(status,-1,"invalid publication buffers");
        if status<0 {return Err(String::from_utf8(msg[..(-status-2) as usize].to_vec()).unwrap())}
        Ok(status as usize)
    }

    fn membership(&self, removed:&[u64], items:&[Item], whole:bool)->Refused<Ids>{
        let updates=items.iter().map(|i|i.node.key()).collect::<Vec<_>>();
        let held=removed.chunks_exact(2).map(|p|p[1] as u32).chain(items.iter().map(|i|i.node.node))
            .map(|id|self.items.get(&id).map_or(u64::MAX,|i|i.node.generation as u64)).collect::<Vec<_>>();
        let mut slots=vec![0;removed.len()/2];
        let mut msg=[0;256];
        let result=scene_k::ffi::scene_membership(removed,&updates,&held,whole,&mut slots,&mut msg).unwrap();
        let n=Self::publication_result(result,&msg)?;
        Ok(slots[..n].iter().map(|&v|(v>>32) as u32).collect())
    }

    #[cfg(exact_apple_canvas)]
    pub fn advance_drawing(&mut self, r:&Revision)->Refusal {
        self.published(r,&[],true)?;
        self.header=r.header;
        Ok(())
    }

    #[cfg(test)]
