from pathlib import Path
here=Path(__file__).parent

def change_pins(src,forward,replace):
    p=src/"native/runs/read.rs"
    s=forward(p.read_text(),{
        "position":"""let mut s=[0;4];
            let mut order=0;
            loop {
                let code=k::sw_path(&mut s,self.entries.len() as u32,order).unwrap();
                let i=s[2] as usize;
                match code{
                    0=>return Err(i),
                    1=>{let p=self.entries[i].place;order=k::sw_page_order(p.0,p.1,place.0,place.1).unwrap();},
                    2=>return Ok(i),
                    _=>unreachable!()
                }
            }""",
        "next_tick":"self.tick=k::sw_page_tick(self.tick).unwrap(); self.tick",
        "bytes":"k::sw_page_bytes(self.decoded as u64,self.entries.capacity() as u64,size_of::<Slot>() as u64).unwrap() as usize",
        "lru_index":"""let mut ticks=[0;TABLE_SLOTS];
            let n=self.entries.len();
            for (dst,s) in ticks.iter_mut().zip(&self.entries){*dst=s.last_used;}
            let i=k::sw_page_oldest(&ticks[..n]).unwrap();
            (i!=u32::MAX).then_some(i as usize)""",
        "insert":"""if let Ok(i)=self.position(place){self.remove(i);}
            let charge=page.bytes() as u64;
            loop {
                let op=k::sw_page_room(self.entries.len() as u32,self.decoded as u64,
                    self.entries.capacity() as u64,size_of::<Slot>() as u64,charge).unwrap();
                match op {
                    0=>break,
                    1=>self.entries=Vec::with_capacity(TABLE_SLOTS),
                    2=>self.remove(self.lru_index().unwrap()),
                    3=>return,
                    _=>unreachable!()
                }
            }
            let last_used=self.next_tick();
            let index=self.position(place).expect_err("a new page");
            self.entries.insert(index,Slot{place,page,last_used});
            self.decoded=k::sw_page_charge(self.decoded as u64,charge,false).unwrap() as usize;
            #[cfg(any(test,feature="observe"))]
            {self.peak=self.peak.max(self.bytes());}""",
        "remove":"""let charge=self.entries.remove(index).page.bytes();
            self.decoded=k::sw_page_charge(self.decoded as u64,charge as u64,true).unwrap() as usize;""",
        "suffix_from":"k::sw_suffix_from(offset,length).unwrap()",
        "read":(here/"window.rs").read_text(),
        "admits":"""#[cfg(any(test,feature="observe"))]
            let skip=self.unbounded_keys;
            #[cfg(not(any(test,feature="observe")))]
            let skip=false;
            k::sw_held_admit(self.rows.is_empty(),self.bytes,self.keys,self.apart as u64,
                key as u64,bytes,window,pointer,skip).unwrap()""",
        "full":"""#[cfg(any(test,feature="observe"))]
            let skip=self.unbounded_keys;
            #[cfg(not(any(test,feature="observe")))]
            let skip=false;
            k::sw_held_full(self.bytes,self.keys,bytes,skip).unwrap()""",
        "below":"""let (lower,start)=side(lo);
            k::sw_part_below(key,start,lower).unwrap()"""
    })
    s=s.replace("self.decoded -= slot.page.bytes();","self.decoded=k::sw_page_charge(self.decoded as u64,slot.page.bytes() as u64,true).unwrap() as usize;")
    start=s.index("    let lo = match lo", s.index("fn clamp<"))
    end=s.index("    (lo, hi)",start)
    s=s[:start]+"""    let (a,left)=side(lo);
    let (b,right)=side(hi);
    let lo=if k::sw_part_clamp(left,&part.first,a!=0,false).unwrap(){Bound::Included(part.first.as_slice())}else{lo};
    let hi=if k::sw_part_clamp(right,&part.last,b!=0,true).unwrap(){Bound::Included(part.last.as_slice())}else{hi};
"""+s[end:]
    p.write_text(s+"""
use crate::k;
fn side(bound:Bound<&[u8]>)->(u32,&[u8]){
    match bound{Bound::Unbounded=>(0,&[]),Bound::Included(b)=>(1,b),Bound::Excluded(b)=>(2,b)}
}
""")
