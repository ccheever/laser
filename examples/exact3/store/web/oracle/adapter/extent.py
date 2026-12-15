"""A session lends the matching descriptor and publishes validated extents."""
def change_extent(src,forward):
    path=src/"native/runs/mod.rs"
    s=forward(path.read_text(),{
        "ready":"""let result=files.len(file);
            let (code,n)=match &result {
                Ok(n)=>(0,*n),
                Err(exact_store_files::Refusal::NotFound)=>(1,0),
                Err(_)=>(2,0)
            };
            match crate::k::sw_extent_ready(code,n).unwrap(){
                0=>Ok(false),
                1=>Ok(true),
                2=>Err(damage("a requested new file is not empty")),
                _=>Err(file_error(result.unwrap_err()))
            }""",
        "measure":"""#[cfg(any(test,feature="observe"))]
            if self.seed==Seed::UnmeasuredFiles{return Ok(())}
            let (length,allocated)=files.run_extent(f.number).map_err(file_error)?;
            let mut lengths=self.lengths.borrow_mut();
            let mut allocations=self.allocations.borrow_mut();
            let mut known=[lengths.get(&f.number).copied().unwrap_or_default(),allocations.get(&f.number).copied().unwrap_or_default()];
            if !crate::k::sw_extent_measure(&mut known,f.end,length,allocated).unwrap(){
                return Err(damage("a run file is shorter than its published end"))
            }
            lengths.insert(f.number,known[0]);
            allocations.insert(f.number,known[1]);
            Ok(())""",
        "check":"""let named=self.files.get(&file);
            let mut c=[0,self.read.get()];
            let mut header=[0;super::RUN_HEADER];
            let checked=self.checked.borrow().contains(&file);
            let measured=self.lengths.borrow().contains_key(&file);
            let kind=values.map_or(0,|v|1+u32::from(v));
            loop{
                let op=crate::k::sw_extent_check(&mut c,named.is_some(),named.is_some_and(|n|n.values),
                            kind,self.measuring,measured,checked).unwrap();
                match op{
                    0=>return Ok(()),
                    1=>self.measure(files,named.unwrap())?,
                    2=>files.read(file,0,&mut header).map_err(file_error)?,
                    3=>{
                        self.read.set(c[1]);
                        let n=named.unwrap();
                        #[allow(unused_mut)]
                        let (mut store,mut id)=(self.store,n.id);
                        #[cfg(any(test,feature="observe"))]
                        if self.seed==Seed::SumOnly{
                            store=u128::from_le_bytes(header[36..52].try_into().unwrap());
                            id=u64::from_le_bytes(header[52..60].try_into().unwrap());
                        }
                        super::run_file(&header,store,id,n.values)?;
                    }
                    4=>{self.checked.borrow_mut().insert(file);return Ok(())}
                    5=>return Err(damage("a table names a run file the root does not")),
                    6=>return Err(damage("a read names a run file of the other kind")),
                    _=>unreachable!()
                }
            }""",
        "count_tails":"""let Some(from)=self.tails else{return Ok(true)};
            #[cfg(any(test,feature="observe"))]
            let whole=self.seed==Seed::WholeCount;
            #[cfg(not(any(test,feature="observe")))]
            let whole=false;
            let mut cursor=[0;2];
            let mut stream=self.files.range(from..);
            loop{
                let next=stream.next().map(|(_,f)|f);
                let n=next.map_or(0,|f|f.number);
                let measured=self.lengths.borrow().contains_key(&n);
                let op=crate::k::sw_extent_next(&mut cursor,n,next.is_some(),next.map_or(0,|f|f.referenced),measured,whole).unwrap();
                match op{
                    0=>{self.tails=None;break}
                    1=>(),
                    2=>self.measure(files,next.unwrap())?,
                    3=>self.check(files,n,None)?,
                    4=>{self.tails=Some(cursor[1]);return Ok(false)}
                    _=>unreachable!()
                }
            }
            #[cfg(any(test,feature="observe"))]
            self.count_files();
            Ok(true)"""
    })
    path.write_text(s)
