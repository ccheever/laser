        let places=uses.calls().map(|(path,range)|u32::from(path==std::path::Path::new(&caller.place.file)
            && range==[caller.place.start,caller.place.end])).collect::<Vec<_>>();
        let mut scanned=0;
        let ticket=k::ses_select_rebind(&places,1,&mut scanned).unwrap();
        #[cfg(test)]
        for _ in 0..scanned{self.count_selection_work(0)}
        let Some(id)=ticket.checked_sub(1) else{return Ok(Err(stale))};
        let current=self.enclosing_callers(id)?;
        let Some((old,new))=held.enclosing.as_ref().zip(current.as_ref()) else{return Ok(Err(stale))};
        if old.len()!=new.len(){return Ok(Err(stale))}
        for (a,b) in old.iter().zip(new) {
            if !k::ses_select_ancestor(a.revision.as_bytes(),b.revision.as_bytes(),
                a.place.file.as_bytes(),b.place.file.as_bytes(),
                a.slice.as_deref().unwrap_or_default().as_bytes(),b.slice.as_deref().unwrap_or_default().as_bytes(),
                a.place.start,a.place.end,b.place.start,b.place.end,a.slice.is_some()&&b.slice.is_some()).unwrap(){
                return Ok(Err(stale))
            }
        }
