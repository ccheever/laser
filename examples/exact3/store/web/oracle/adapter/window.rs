let mut missed=false;
let mut plan=[0;4];
loop{
    let (from,held)=self.suffix.as_ref().map_or((0,0),|(n,b)|(*n,b.len() as u64));
    let op=k::sw_window(self.offset,self.length,at,out.len() as u64,self.index_at,from,held,
        self.resident.is_some(),self.ahead,self.suffix.is_some(),self.cached,missed,&mut plan).unwrap();
    let place=(self.file,plan[0]);
    match op{
        0=>return Err(FileRefusal::ShortRead),
        1|3=>{
            let input=if op==1{self.resident.unwrap()}else{&self.suffix.as_ref().unwrap().1};
            let start=plan[1] as usize;
            out.copy_from_slice(&input[start..start+out.len()]);
            return Ok(());
        }
        2=>self.read_suffix()?,
        4=>{
            if self.parts.blocks.borrow_mut().get(place,out,||self.files.check_run(self.file))?{
                self.parts.count_read(5);
                return Ok(());
            }
            missed=true;
        }
        5=>{
            let read=&self.parts.read;
            read.set(read.get()+out.len() as u64);
            if plan[2]!=0{self.parts.count_read(plan[2] as usize);}
            self.files.read(place.0,place.1,out)?;
            if plan[3]!=0{self.parts.blocks.borrow_mut().insert(place,out);}
            return Ok(());
        }
        _=>unreachable!()
    }
}
