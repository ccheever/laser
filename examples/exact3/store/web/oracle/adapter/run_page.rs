#[cfg(feature="observe")]
let _part=span(Part::Index);
#[cfg(test)]
let twice=defect==Defect::PageTwice;
#[cfg(not(test))]
let twice=false;
let mut c=[0,self.fetched.get()];
let mut page=None;
let mut buffer=[0;BLOCK_BYTES];
let mut longest=0;
loop {
    let op=k::sw_run_page_io(&mut c,cached,twice,page.is_some(),child.length,self.max_key.try_into().unwrap(),longest).unwrap();
    self.fetched.set(c[1]);
    match op {
        1=>page=self.cache.borrow_mut().get(child.offset),
        2=>{
            let bytes=&mut buffer[..child.length as usize];
            #[cfg(feature="observe")]
            let _part=span(Part::File);
            crate::write_span!(Read,bytes.len(),files.read(self.file.number,child.offset,bytes)).map_err(file_error)?;
        }
        3=>files.read(self.file.number,child.offset,&mut buffer[..child.length as usize]).map_err(file_error)?,
        4=>{
            let bytes=&buffer[..child.length as usize];
            longest=verify(bytes,child.offset,level,self.index_at,child.sum,Some(child.first),next,wide,#[cfg(test)] defect)?.0 as u32;
        }
        5|6=>{
            let loan=page.get_or_insert_with(||Page{entries:Rc::from(&buffer[..child.length as usize-CHECKSUM]),offset:child.offset,level});
            if op==6{return Ok(page.unwrap())}
            self.cache.borrow_mut().put(loan.clone(),#[cfg(test)] defect);
        }
        _=>return Err(invalid())
    }
}
