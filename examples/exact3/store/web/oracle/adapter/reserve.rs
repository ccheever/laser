use crate::k;
let slice=self.slice_bytes();
let mut c=[0,self.read_room(),0,0,0,0,0];
let mut ends=Vec::<[u64;2]>::new();
let mut sources=Vec::<u32>::new();
'plan: for w in &self.writes.borrow().writes{
    let source=w.copy.map_or(0,|copy|copy.file());
    let header=if w.copy.is_some(){self.header_read(source)}else{0};
    loop{
        let op=k::sw_reserve_write(&mut c,ends.as_flattened_mut(),&mut sources,slice,w.at,w.len(),
            w.bytes.len() as u64,header,w.file,source,w.copy.is_some(),w.value).unwrap();
        match op{
            0=>break 'plan,
            1=>continue 'plan,
            2=>ends.resize(k::sw_job_storage(c[2] as u32,ends.len() as u32).unwrap() as usize,[0;2]),
            3=>sources.resize(k::sw_job_storage(c[3] as u32,sources.len() as u32).unwrap() as usize,0),
            _=>unreachable!()
        }
    }
}
let wanted=ends[..c[2] as usize].iter().map(|&[file,end]|(file as u32,end)).collect::<Vec<_>>();
let reserved=files.reserve_runs(&wanted);
for (file,end) in wanted{
    let (length,allocated)=if reserved.is_ok(){(0,0)}else{
        let Ok(pair)=files.run_extent(file) else {continue};
        pair
    };
    let known=self.allocations.get_mut().entry(file).or_default();
    *known=k::sw_reserve_charge(*known,end,length,allocated,reserved.is_ok()).unwrap();
}
reserved.map_err(file_error)?;
let mut ready=false;
loop{
    let mut writes=self.writes.borrow_mut();
    let front=writes.writes.front();
    let op=k::sw_reserve_next(&mut c,slice,ready,front.is_some(),front.map_or(0,Write::len),front.is_some_and(|w|w.value)).unwrap();
    match op{
        0=>return Ok(c[5]),
        1=>{
            drop(writes);
            if !self.read_copy(files)?{
                if c[4]!=0{self.read_copy(files)?;}
                return Ok(c[5])
            }
            ready=true;
        }
        2=>{
            let write=front.unwrap();
            let file=write.file;
            let at=write.at;
            let bytes=&write.bytes[..c[6] as usize];
            crate::write_span!(Write,c[6],files.write(file,at,bytes)).map_err(file_error)?;
            #[cfg(any(test,feature="observe"))]
            let early=self.seed==super::Seed::PublishBeforeWhole;
            #[cfg(not(any(test,feature="observe")))]
            let early=false;
            let holder=self.holder.as_mut().expect("a holder");
            let known=holder.written.entry(file).or_default();
            let length=self.lengths.get_mut().entry(file).or_default();
            let mut marks=[*known,*length];
            let take=k::sw_reserve_done(&mut c,&mut marks,at,write.bytes.len() as u64,early).unwrap();
            [*known,*length]=marks;
            writes.take_front(take);
            ready=false;
        }
        3=>{
            drop(writes);
            self.read_copy(files)?;
            return Ok(c[5])
        }
        _=>unreachable!()
    }
}
