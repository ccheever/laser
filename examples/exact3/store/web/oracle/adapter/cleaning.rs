use crate::k;
let victim = self.victim().expect("a file to clean");
let (used, live) = self.totals();
let mut c = [0; 9];
let (previous, waste) = self.cleaning.map_or((0,0),|(n,w)|(u64::from(n)+1,w));
assert!(k::sw_clean_start(&mut c,victim,previous,waste,used,live,self.stop(),self.list.len().try_into().unwrap()).unwrap());
self.cleaning = Some((victim,c[5]));
for stream in &mut self.streams {
    if k::sw_clean_seal(&c,stream.open.map_or(0,|f|u64::from(f)+1)).unwrap() {
        stream.open = None;
    }
}
let files=s.files.get_mut();
loop {
    let at=k::sw_clean_load(&mut c).unwrap();
    if at==u32::MAX { break }
    self.load(files,at as usize)?;
}
let mut out=self.appends(2,s.ahead);
let mut state=[0;3];
assert!(k::sw_job_reset(&mut state,true).unwrap());
let mut pins: Vec<[u64;4]>=Vec::new();
let mut copies: Vec<Part>=Vec::new();
let mut gone=Vec::new();
let mut held=std::rc::Rc::new(Vec::<Part>::new());
let (mut remove,mut insert)=(Vec::new(),Vec::new());
let pages=self.moves_pages();
let mut reached=false;
loop {
    let input=held.get(c[2] as usize);
    let (file,offset)=input.map_or((0,0),|p|(p.file,p.offset));
    let op=k::sw_clean_step(&mut c,&state,pins.as_flattened(),held.len().try_into().unwrap(),file,offset,out.written[0]+out.written[1],pages,reached).unwrap();
    let at=c[1] as usize;
    match op {
        0=>break,
        1=>{
            held=self.list[at].held.borrow().clone().expect("a loaded run");
            remove.clear();
            insert.clear();
        }
        2|7=>(),
        3|4=>{
            let part=input.unwrap();
            let id=if op==3 {
                let length=u64::from(part.length);
                self.note_copy(part.rows,length);
                self.count_built(0);
                let mut copy=part.clone();
                (copy.file,copy.offset)=out.copy(files,length,Copy::Part{file,offset,length},Cause::Part)?;
                self.copy_summary(part,&copy);
                let size=k::sw_job_storage(state[1],pins.len().try_into().unwrap()).unwrap();
                assert_ne!(size,u32::MAX);
                if size as usize!=pins.len() {
                    pins.resize(size as usize,[0;4]);
                    assert!(k::sw_job_grow(&state,pins.as_flattened_mut()).unwrap());
                }
                let id=k::sw_job_pin(&mut state,pins.as_flattened_mut(),file,offset).unwrap() as usize;
                assert_eq!(id,copies.len());
                copies.push(copy);
                gone.push((file,offset));
                id
            } else { c[8] as usize };
            remove.push(part.first.clone());
            insert.push(copies[id].clone());
        }
        5=>reached=self.reaches(files,self.list[at].root,victim)?,
        6=>{
            let mut table=Table::new(PageIo{parts:self,files,out:Some(&mut out)});
            table.moving=pages.then_some(victim);
            let root=table.rewrite(Some(self.list[at].root),&remove,&insert)?.expect("a cleaned table lists its parts");
            let mut parts=Vec::with_capacity(held.len());
            let mut places=[[0;2];32];
            let mut handles=[0;32];
            for group in held.chunks(places.len()){
                for (slot,part) in places.iter_mut().zip(group){*slot=[u64::from(part.file),part.offset];}
                let loans=&mut handles[..group.len()];
                assert!(k::sw_clean_places(&state,pins.as_flattened(),places[..group.len()].as_flattened(),loans).unwrap());
                parts.extend(group.iter().zip(loans.iter()).map(|(p,&id)|match id{
                    u32::MAX=>p.clone(),
                    _=>copies[id as usize].clone(),
                }));
            }
            let run=self.run_of(files,root,parts)?;
            run.adjacent.set(self.list[at].adjacent.get());
            self.list[at]=run;
        }
        _=>unreachable!(),
    }
}
self.forget(&gone);
let written=out.written[0]+out.written[1];
let stalled=(self.stalled,self.values_stalled);
self.finish_job(s,&mut out,Job{ frozen:false,from:0,to:0 },2)?;
(self.stalled,self.values_stalled)=stalled;
let present=self.files.contains_key(&victim);
let (used,live)=if present {(0,0)}else{self.totals()};
let result=k::sw_clean_finish(&c,present,used,live).unwrap();
match result {
    0=>self.count_cleaning(written,0),
    1|2=>{
        self.cleaning=None;
        self.stalled=result==2;
        self.count_cleaning(written,1);
    }
    _=>unreachable!()
}
Ok(())
