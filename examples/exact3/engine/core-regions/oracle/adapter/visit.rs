        crate::extent(items.len(),4,0)?;
        let mut repeats=Counts::new(items.len());
        let mut names=Vec::with_capacity(items.len());
        let mut state=[0;2];
        let mut reply=0;
        loop {
            let op=regions_k::ffi::cr_visit(&mut state,crate::count32(items.len())?,reply).unwrap();
            if op==3{return Ok(())}
            let index=state[0] as usize;
            let mut frame=Item::row(scope,Some(region),&items[index],index);
            match op {
                1=>{
                    let (identity,bytes)=self.identity(key,p,&mut frame,&mut repeats,budget)?;
                    if let Some(keep)=hook.as_deref_mut(){keep.charge_outer(p,bytes)?;}
                    names.push(identity);
                }
                2=>emit(0,core::mem::take(&mut names[index]),&mut frame,budget,hook)?,
                _=>unreachable!()
            }
            reply=1;
        }
    }
