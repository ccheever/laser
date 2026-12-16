from pathlib import Path
import re
here=Path(__file__).parent

# Each function of values.rs runs as a loop over K's turns. K asks one
# row at a time; the adapter performs exactly that row and answers it.
# The adapter keeps the error a refused row returned and the bytes the
# host read, and returns what K's end names.
def change_values(src,forward,replace):
    path=src/"native/runs/values.rs"
    s=path.read_text()
    start=s.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub(crate) struct Pointer {")
    end=s.index("\n}\n",start)+3
    s=s[:start]+"pub(crate) type Pointer = k::SwPointer;\n"+s[end:]
    for name in ["Outcome","Extent"]:
        m=re.search(r"(?ms)^(?:///[^\n]*\n)+#\[derive\([^)]*\)\]\nenum "+name+r" \{.*?\n\}\n",s)
        s=s[:m.start()]+s[m.end():]
    start=s.index("pub(crate) struct Gather {")
    end=s.index("\n}\n",start)+3
    s=s[:start]+"""pub(crate) struct Gather {
    pub(crate) extents: Vec<(u32, u64, u64)>,
    ext: Vec<[u64; 4]>,
    places: Vec<[u64; 2]>,
    order: Vec<u32>,
    held: Vec<u32>,
    bytes: Vec<Vec<u8>>,
}
"""+s[end:]
    s=forward(s,{
        "encode":"""let mut b=vec![0;crate::run::POINTER];
        assert!(k::sw_value_encode(&self,&mut b).unwrap());
        b""",
        "decode":"""let mut p=k::sw_value_pointer().unwrap();
        if !k::sw_value_decode(b,&mut p).unwrap(){
            return Err(damage(REASONS[5]))
        }
        Ok(p)""",
        "bit":"k::sw_value_bit(&self).unwrap()",
        "apart":"""#[cfg(any(test,feature="observe"))]
        let (never,seeded)=(self.seed==super::Seed::NeverApart,self.seed==super::Seed::ApartAt4096);
        #[cfg(not(any(test,feature="observe")))]
        let (never,seeded)=(false,false);
        #[cfg(feature="observe")]
        let set=WRITES_APART_AT.get() as u64;
        #[cfg(not(feature="observe"))]
        let set=0;
        let threshold=k::sw_value_threshold(seeded,set).unwrap();
        let (mut s,mut r,mut p)=([0u32],k::sw_value_row().unwrap(),k::sw_value_pointer().unwrap());
        let (present,bytes)=(value.is_some(),value.as_ref().map_or(0,|v|v.len() as u64));
        let mut kept=None;
        loop{
            let (state,answer)=match k::sw_value_apart(&mut s,&mut r,&mut p,present,form==Form::Log,form==Form::Pointer,bytes,threshold,never).unwrap(){
                11=>{
                    let apart=out.apart.as_mut().expect("a flush writes values apart");
                    match apart.append(files,value.as_deref().unwrap_or_default(),Cause::Value){
                        Ok((file,offset))=>{assert!(k::sw_value_placed(&mut p,file,offset).unwrap());(2,0)}
                        Err(e)=>{kept=Some(e);(4,0)}
                    }
                }
                5=>(2,u64::from(checksum(&[value.as_deref().unwrap_or_default()]))),
                20=>{
                    changes.push(Change{key:key.to_vec(),file:p.file,bytes:i64::from(p.length)});
                    return Ok((Some(p.encode()),true))
                }
                22=>return Err(kept.take().expect("a refused row")),
                27=>return Err(Refusal::Full),
                28=>return Ok((value,r.tag==1)),
                _=>unreachable!()
            };
            assert!(k::sw_value_answer(&mut r,state,answer).unwrap());
        }""",
        "account":"""#[cfg(any(test,feature="observe"))]
        let drops=self.seed==super::Seed::DropsAsMet;
        #[cfg(not(any(test,feature="observe")))]
        let drops=false;
        for change in changes{
            let (mut s,mut r)=([0,if drops{64}else{0}],k::sw_value_row().unwrap());
            loop{
                let f=self.files.get(&change.file);
                let (valid,referenced)=(f.is_some_and(|f|f.values),f.map_or(0,|f|f.referenced));
                match k::sw_value_change(&mut s,&mut r,&change.key,through.unwrap_or_default(),through.is_some(),change.file,change.bytes,valid,referenced).unwrap(){
                    12=>self.take_staged(&[(r.file,0)],super::spare::VALUES),
                    13=>self.files.get_mut(&r.file).expect("a listed value file").referenced=r.length,
                    20=>break,
                    21=>return Err(damage(REASONS[r.tag as usize])),
                    _=>unreachable!()
                }
                assert!(k::sw_value_answer(&mut r,2,0).unwrap());
            }
        }
        Ok(())""",
        "values":"""let gather=self.plan_reads(pointers,None);
        let mut s=[0,self.value_flags()|if multiple{8}else{0}|if self.advice_late(){4}else{0},0,0,0,0];
        let mut r=k::sw_value_row().unwrap();
        let mut outcomes=vec![0;gather.ext.len()];
        let mut values=vec![Vec::<u8>::new();pointers.len()];
        let mut kept=None;
        loop{
            let pointer=pointers.get(s[4] as usize).copied().unwrap_or_default();
            let (state,answer)=match k::sw_value_gather(&mut s,&mut r,gather.ext.as_flattened(),&gather.order,gather.places.as_flattened(),&mut outcomes,pointer).unwrap(){
                1=>answered(self.check(files,r.file,Some(true)),&mut kept),
                3=>{
                    let members=&gather.order[r.tag as usize..][..r.count as usize];
                    for &id in members{values[id as usize]=vec![0;value_bytes(pointers[id as usize]) as usize];}
                    let mut slots:Vec<_>=values.iter_mut().map(|v|Some(v.as_mut_slice())).collect();
                    let mut outs:Vec<_>=members.iter().filter_map(|&id|slots[id as usize].take()).collect();
                    match files.read_into(r.file,r.offset,&mut outs){
                        Ok(())=>(2,0),
                        Err(exact_store_files::Refusal::ShortRead)=>(3,0),
                        Err(e)=>{kept=Some(file_error(e));(4,0)}
                    }
                }
                4=>{self.meter(r.length,r.count);(2,0)}
                5=>(2,u64::from(checksum(&[&values[r.tag as usize]]))),
                6=>{values[r.tag as usize][0]^=1;(2,0)}
                7=>{self.advise_batch(files,&gather.extents[r.tag as usize..][..r.count as usize]);(2,0)}
                10=>{
                    let at=r.tag as usize;
                    // The answer's partial bytes are freed before the value is read alone.
                    values[at]=Vec::new();
                    match self.value(files,pointers[at]){
                        Ok(value)=>{values[at]=value;(2,0)}
                        Err(e)=>{kept=Some(e);(4,0)}
                    }
                }
                20=>return Ok(values),
                21=>return Err(damage(REASONS[r.tag as usize])),
                22=>return Err(kept.take().expect("a refused row")),
                23=>return Err(file_error(exact_store_files::Refusal::ShortRead)),
                _=>unreachable!()
            };
            assert!(k::sw_value_answer(&mut r,state,answer).unwrap());
        }""",
        "plan_reads":"""#[cfg(any(test,feature="observe"))]
        let (alone,tight,uncharged)=(self.seed==super::Seed::ValuesReadAlone,self.seed==super::Seed::NoGaps,self.seed==super::Seed::GapsUncharged);
        #[cfg(not(any(test,feature="observe")))]
        let (alone,tight,uncharged)=(false,false,false);
        let mut limits=[0;2];
        let joined=k::sw_value_limits(window.unwrap_or(0),window.is_some(),alone,tight,uncharged,&mut limits).unwrap();
        Gather::planned(&self.files,pointers,Joins{joined,gap:limits[0],total:limits[1]})""",
        "advise":"""let mut pending=extents;
        loop{
            let n=k::sw_detached_advice(multiple,pending.len() as u32).unwrap() as usize;
            if n==0{return}
            let (batch,rest)=pending.split_at(n);
            self.advise_batch(files,batch);
            pending=rest;
        }""",
        "resolve":"""let mut s=[0,self.value_flags()];
        let mut r=k::sw_value_row().unwrap();
        let mut kept=None;
        let (e,within,length)=loop{
            let (state,answer)=match k::sw_value_window(&mut s,&mut r,gather.ext.as_flattened(),gather.places.as_flattened(),&mut gather.held,pointer,at as u32).unwrap(){
                1=>answered(self.check(files,r.file,Some(true)),&mut kept),
                4=>{self.meter(r.length,r.count);(2,0)}
                5=>(2,u64::from(checksum(&[&gather.bytes[r.tag as usize][r.offset as usize..][..r.length as usize]]))),
                8=>{
                    let mut bytes=vec![0;r.length as usize];
                    match files.read(r.file,r.offset,&mut bytes){
                        Ok(())=>{gather.bytes[r.tag as usize]=bytes;(2,0)}
                        Err(exact_store_files::Refusal::ShortRead)=>{gather.bytes[r.tag as usize]=bytes;(3,0)}
                        Err(e)=>{let kind=file_kind(&e);kept=Some(file_error(e));(4,kind)}
                    }
                }
                9=>{gather.bytes[r.tag as usize]=Vec::new();(2,0)}
                21=>return Err(damage(REASONS[r.tag as usize])),
                22=>return Err(kept.take().expect("a refused row")),
                24=>break (r.tag as usize,r.offset as usize,r.length as usize),
                25=>return self.value(files,pointer).map(Got::Owned),
                26=>{
                    let mut value=gather.bytes[r.tag as usize][r.offset as usize..][..r.length as usize].to_vec();
                    value[0]^=1;
                    return Ok(Got::Owned(value))
                }
                _=>unreachable!()
            };
            assert!(k::sw_value_answer(&mut r,state,answer).unwrap());
        };
        Ok(Got::Lent(&gather.bytes[e][within..][..length]))""",
        "value":"""let mut s=[0,self.value_flags()];
        let mut r=k::sw_value_row().unwrap();
        let (listed,end)=Pointer::decode(pointer).ok().and_then(|p|self.files.get(&p.file)).map_or((false,0),|f|(f.values,f.end));
        let mut value=Vec::new();
        let mut kept=None;
        loop{
            let (state,answer)=match k::sw_value_get(&mut s,&mut r,pointer,listed,end).unwrap(){
                1=>answered(self.check(files,r.file,Some(true)),&mut kept),
                2=>{
                    value=vec![0;r.length as usize];
                    match files.read(r.file,r.offset,&mut value){
                        Ok(())=>(2,0),
                        Err(e)=>{kept=Some(file_error(e));(4,0)}
                    }
                }
                4=>{self.meter(r.length,r.count);(2,0)}
                5=>(2,u64::from(checksum(&[&value]))),
                6=>{value[0]^=1;(2,0)}
                20=>return Ok(value),
                21=>return Err(damage(REASONS[r.tag as usize])),
                22=>return Err(kept.take().expect("a refused row")),
                _=>unreachable!()
            };
            assert!(k::sw_value_answer(&mut r,state,answer).unwrap());
        }""",
        "check_value":"""#[cfg(any(test,feature="observe"))]
        let skip=self.seed==super::Seed::UncheckedValues;
        #[cfg(not(any(test,feature="observe")))]
        let skip=false;
        let actual=if skip{0}else{checksum(&[value])};
        if k::sw_value_valid(expected,actual,skip).unwrap(){Ok(())}
        else{Err(damage(REASONS[6]))}""",
        "free_spent":"""let e=k::sw_value_spent(&mut self.held).unwrap();
        assert_ne!(e,u32::MAX);
        if e!=0{self.bytes[e as usize-1]=Vec::new();}""",
        "planned":"""let len=pointers.len();
        let mut input=vec![[0u64;4];len];
        for (p,&b) in input.iter_mut().zip(pointers){
            if k::sw_detached_decode(b,p).unwrap(){
                p[3]=files.get(&(p[0] as u32)).filter(|f|f.values).map_or(0,|f|f.end);
            }
        }
        let mut order=vec![0u32;len];
        let mut ext=vec![[0u64;4];len];
        let mut places=vec![[0u64;2];len];
        let n=k::sw_detached_plan(input.as_flattened(),&mut order,ext.as_flattened_mut(),places.as_flattened_mut(),joins.joined,joins.gap,joins.total).unwrap() as usize;
        ext.truncate(n);
        let mut held=vec![0;2*n+1];
        assert!(k::sw_value_hold(ext.as_flattened(),&mut held).unwrap());
        Self{extents:ext.iter().map(|e|(e[0] as u32,e[1],e[2])).collect(),ext,places,order,held,bytes:vec![Vec::new();n]}""",
    })
    s=replace(s,"check_value_range","""let f=files.get(&p.file);
        match k::sw_detached_range(f.is_some_and(|f|f.values),p.offset,p.length as u64,f.map_or(0,|f|f.end)).unwrap(){
            0=>Ok(()),
            n=>Err(damage(REASONS[n as usize])),
        }""",1)
    s+="""
use crate::k;

/// The damage K names by its reason.
const REASONS: [&str; 10] = [
    "",
    "a pointer names no listed value file",
    "a pointer names an empty value",
    "a pointer names a value past the batch limit",
    "a pointer names bytes past its value file's published end",
    "a pointer is not 20 bytes",
    "a value fails its pointer's checksum",
    "a value's extent was freed before it was read",
    "a pointer names a run file not of values",
    "a value file's referenced bytes fall below zero",
];

/// A refused row's answer, the refusal kept for K's end.
fn answered(result: Result<(), Refusal>, kept: &mut Option<Refusal>) -> (u32, u64) {
    match result {
        Ok(()) => (2, 0),
        Err(e) => {
            *kept = Some(e);
            (4, 0)
        }
    }
}

/// The kind of a file refusal, as sw_file_error numbers it.
fn file_kind(e: &exact_store_files::Refusal) -> u64 {
    match e {
        exact_store_files::Refusal::NotFound => 1,
        exact_store_files::Refusal::ShortRead => 2,
        exact_store_files::Refusal::NoSpace => 3,
        exact_store_files::Refusal::Host(_) => 4,
        exact_store_files::Refusal::AccessDenied(_) => 5,
    }
}

impl Parts {
    /// The reference's test seeds as K's flags.
    fn value_flags(&self) -> u32 {
        #[cfg(any(test, feature = "observe"))]
        {
            use super::Seed::*;
            [(UncheckedValues, 1), (ChangesReadValue, 2), (RetriesRefused, 16), (TrustsShort, 32), (ShortAtOnce, 64)]
                .iter()
                .filter(|(seed, _)| self.seed == *seed)
                .map(|(_, flag)| flag)
                .sum()
        }
        #[cfg(not(any(test, feature = "observe")))]
        0
    }

    fn meter(&self, length: u64, reads: u32) {
        self.read.set(self.read.get() + length);
        if reads != 0 {
            self.count_read(reads as usize);
        }
    }

    fn advise_batch(&self, files: &mut (impl FileLayer + RunFiles), batch: &[(u32, u64, u64)]) {
        let _ = files.advise(batch);
        #[cfg(any(test, feature = "observe"))]
        {
            let mut counts = self.counts.get();
            counts.advised[0] += 1;
            counts.advised[1] += batch.len() as u64;
            self.counts.set(counts);
        }
    }
}
"""
    path.write_text(s)
