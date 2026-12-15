use exact_scene::{Entry,Presentation};
use std::{cell::{Cell,RefCell},collections::{BTreeMap,BTreeSet},io::Write};
type Ids=BTreeSet<u32>;
struct Rows<R>{
    entries:BTreeMap<u64,(R,String)>,
    reads:RefCell<Vec<u64>>,
    work:Cell<Sample>,
}
#[derive(Clone,Copy,Default)]
struct Sample{entry_reads:usize}
impl<R> Rows<R>{
    fn count(&self,f:impl FnOnce(&mut Sample)){
        let mut sample=self.work.get();
        f(&mut sample);
        self.work.set(sample);
    }
    fn get(&self,visit:&u64)->Option<&(R,String)>{
        self.reads.borrow_mut().push(*visit);
        self.entries.get(visit)
    }
}
mod original{ include!(concat!(env!("TMPDIR"),"/entry_oracle.rs")); }

fn pack(e:Entry)->[u64;5]{
    #[cfg(exact_native)] let stack=e.stack().unwrap_or(0);
    #[cfg(not(exact_native))] let stack=0u32;
    [e.visit,e.node as u64 | (e.outlet as u64)<<32,e.order as u64 | (e.column as u64)<<32,
     e.modal_group as u64 | (e.presentation as u64)<<32,stack as u64]
}
fn main(){
    let mut dst=std::fs::OpenOptions::new().create(true).append(true).open("navigation.bin").unwrap();
    let mut put=|x:u64|dst.write_all(&x.to_le_bytes()).unwrap();
    let mut index=original::EntryIndex::default();
    let mut rows=Rows{entries:BTreeMap::new(),reads:RefCell::default(),work:Cell::default()};
    let (mut covered,mut modals)=(Ids::new(),Ids::new());
    let last=u64::MAX;
    let events=[
        (0,0,0,0,0,0,0,0),(1,3,7,1,0,0,0,0),(2,3,7,2,1,0,0,0),
        (last,4,7,2,0,0,0,0),(3,0,0,3,0,0,0,0),(4,5,8,4,1,0,1,0),
        (3,6,7,3,0,0,0,1),(4,5,8,4,0,9,1,0),(1,3,7,1,1,3,0,1),
        (2,3,7,2,0,3,0,1),(3,0,0,3,0,0,0,1),(3,6,7,3,0,3,2,1),
        (last,4,4,0x80000002,0,10,3,0),(1,3,7,5,0,0,0,0),
        (2,3,7,6,0,0,0,0),(3,6,7,3,0,0,2,0),
        (last,99,0,0,0,0,0,0),(4,99,0,0,0,0,0,0),(0,99,0,0,0,0,0,0),
        (1,99,0,0,0,0,0,0),(2,99,0,0,0,0,0,0),(3,99,0,0,0,0,0,0),
    ];
    for (i,(visit,node,outlet,order,presentation,group,column,_stack)) in events.into_iter().enumerate(){
        let old=rows.entries.remove(&visit).map(|p:(Entry,String)|p.0);
        let new=(node!=99).then(||{
            let e=Entry::new(visit,node,outlet,order,presentation,1,group,column);
            #[cfg(exact_native)]
            let e={let mut e=e;e.presented_stack=_stack;e};
            rows.entries.insert(visit,(e,String::new()));
            e
        });
        let keep=i==events.len()-1;
        put(cfg!(exact_native) as u64 | (i==0) as u64 *2 | keep as u64 *4);
        put((old.is_some() as u64+new.is_some() as u64)*6);
        for (flag,e) in [(0,old),(1,new)]{
            if let Some(e)=e{put(flag);for x in pack(e){put(x)}}
        }
        index.update([(old,new)],&rows,&mut covered,&mut modals,keep);
        let visits=rows.reads.take();
        assert_eq!(rows.work.take().entry_reads,visits.len());
        put(visits.len() as u64*5);
        for visit in visits{
            let mut answer=[visit,0,0,0,0];
            if let Some((e,_))=rows.entries.get(&visit){answer=pack(*e)}
            for x in answer {put(x)}
        }
        let words=index.words();
        put(words.len() as u64);
        for x in words{put(x)}
        for set in [&covered,&modals]{put(set.iter().fold(0,|bits,id|bits|(1u64<<id)))}
        let refs=index.refs();
        assert_eq!(index.referring(7).collect::<BTreeSet<_>>(),refs.get(&7).cloned().unwrap_or_default());
        let refs=index.referring(7).collect::<Vec<_>>();
        put(refs.len() as u64);
        for x in refs{put(x)}
    }
}
