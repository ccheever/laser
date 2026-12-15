{
    let mut job=self.job_pages.borrow_mut();
    if k::sw_job_reset(&mut job.state,true).unwrap(){
        for run in self.list.iter().rev(){
            job.push(run.root,None);
        }
    }
}
let mut io=PageIo{parts:self,files,out:None};
let mut children=Vec::new();
loop{
    let mut request=[0;5];
    let op={
        let job=self.job_pages.borrow();
        let header=match job.state[2].checked_sub(1){
            None=>0,
            Some(i)=>self.header_read(job.pending[i as usize][0] as u32)
        };
        k::sw_job_page(&job.state,job.addresses.as_flattened(),job.pending.as_flattened(),self.read_room(),header,&mut request).unwrap()
    };
    let at=Ref{file:request[0] as u32,offset:request[1],checksum:request[2] as u32};
    let expected=u8::try_from(request[3]).ok();
    match op{
        0=>return Ok(true),
        1=>{
            let job=self.job_pages.borrow();
            let page=&job.pages[request[4] as usize];
            page.matches(at)?;
            page.check_level(expected)?;
            // Preserve the pinned oracle's failure for a duplicate
            // reference with the same checksum and expected level.
            panic!("RefCell already borrowed");
        }
        2=>{
            let page=io.checked(at)?;
            page.check_level(expected)?;
            let mut job=self.job_pages.borrow_mut();
            assert!(k::sw_job_pop(&mut job.state).unwrap());
            page.push_children(&mut children);
            for (child,level) in children.drain(..){job.push(child,level);}
            job.insert((at.file,at.offset),page);
        }
        3=>{
            return Ok(self.finish_read(0,false))
        }
        _=>unreachable!()
    }
}
