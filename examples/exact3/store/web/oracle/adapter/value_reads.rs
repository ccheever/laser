let gather=self.plan_reads(pointers,None);
let late=self.advice_late();
if !late { self.advise(files,&gather.extents,multiple); }
let mut values=vec![Vec::<u8>::new();pointers.len()];
let mut outcomes=Vec::with_capacity(gather.extents.len());
let mut first=0;
#[cfg(any(test,feature="observe"))]
let (retries,trusts,immediate)=(self.seed==super::Seed::RetriesRefused,self.seed==super::Seed::TrustsShort,self.seed==super::Seed::ShortAtOnce);
#[cfg(not(any(test,feature="observe")))]
let (retries,trusts,immediate)=(false,false,false);
for (extent,&(file,offset,length)) in gather.extents.iter().enumerate() {
    let count=gather.count[extent];
    let last=k::sw_value_span(first,count,gather.order.len().try_into().unwrap()).unwrap();
    let members=&gather.order[first as usize..last as usize];
    first=last;
    let read=self.check(files,file,Some(true)).and_then(|()| {
        for &id in members {values[id as usize]=vec![0;value_bytes(pointers[id as usize]) as usize];}
        let mut slots:Vec<_>=values.iter_mut().map(|v|Some(v.as_mut_slice())).collect();
        let mut outs:Vec<_>=members.iter().map(|&id|slots[id as usize].take().unwrap()).collect();
        match files.read_into(file,offset,&mut outs) {
            Ok(())=>Ok(0),
            Err(exact_store_files::Refusal::ShortRead)=>Ok(1),
            Err(e)=>Err(file_error(e)),
        }
    });
    let outcome=k::sw_value_outcome(read.as_ref().copied().unwrap_or(2),count,retries,trusts,immediate).unwrap();
    match outcome {
        0=>self.read.set(self.read.get()+length),
        1|2=>(),
        3=>return Err(read.err().unwrap_or_else(||file_error(exact_store_files::Refusal::ShortRead))),
        _=>unreachable!()
    }
    outcomes.push(outcome);
}
if late { self.advise(files,&gather.extents,multiple); }
for (at,pointer) in pointers.iter().enumerate() {
    let extent=gather.places[at].map_or(u32::MAX,|p|p.0 as u32);
    match k::sw_value_resolve(&outcomes,extent).unwrap() {
        0=>{
            self.count_read(2);
            self.check_value(&values[at],Pointer::decode(pointer)?.checksum)?;
            #[cfg(any(test,feature="observe"))]
            if self.seed==super::Seed::ChangesReadValue {values[at][0]^=1;}
        }
        1=>{
            values[at]=Vec::new();
            values[at]=self.value(files,pointer)?;
        }
        2=>return Err(file_error(exact_store_files::Refusal::ShortRead)),
        _=>unreachable!()
    }
}
Ok(values)
