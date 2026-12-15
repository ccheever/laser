        if held.rows.is_empty(){return Ok(true)}
        (held.bytes,held.keys,held.apart)=(0,0,0);
        let pointers:Vec<_>=held.rows.iter().filter(|row|row.2).map(|row|row.1.as_slice()).collect();
        let count=pointers.len() as u32;
        let n=held.rows.len() as u32;
        #[cfg(any(test,feature="observe"))]
        let lone=self.seed==super::Seed::AdvisesLoneValue;
        #[cfg(not(any(test,feature="observe")))]
        let lone=false;
        let late=self.advice_late();
        let mut gather=self.plan_reads(&pointers,Some(window));
        let extents=gather.extents.clone();
        let advise=|multiple|if let Ok(mut files)=files.try_borrow_mut(){self.advise(&mut *files,&extents,multiple);};
        let mut s=[0;5];
        for (key,bytes,pointer) in &held.rows{
            let step=|s:&mut [u32],more|k::sw_range_visit(s,n,count,*pointer,more,late,lone).unwrap();
            let mut op=step(&mut s,true);
            if op==1{
                advise(s[4]!=0);
                op=step(&mut s,true);
            }
            let got;
            let value=if op==2{
                got=self.resolve(&mut *files.try_borrow_mut().map_err(|_|Refusal::Busy)?,&mut gather,s[2] as usize,bytes)?;
                op=step(&mut s,true);
                if op==1{
                    advise(s[4]!=0);
                    op=step(&mut s,true);
                }
                got.as_slice()
            }else{bytes.as_slice()};
            assert_eq!(op,3);
            match step(&mut s,visit(key,value)){
                5=>return Ok(false),
                4=>gather.free_spent(),
                _=>unreachable!()
            }
            if step(&mut s,true)==0{break}
        }
        drop(pointers);
        held.rows.clear();
        Ok(true)
