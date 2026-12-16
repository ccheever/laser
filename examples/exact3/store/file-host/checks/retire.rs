// Compiled twice with exactly the same driver. Only retire.rs changes.
// Record every host request, including failed attempts, and expose the
// observation after every return, even after an injected error.
use crate::{fh_k, Retired, Snapshot};
use std::{collections::BTreeMap, io, path::{Path,PathBuf}};
mod retire;
mod names {
    pub enum Op { Length }
    pub fn tally(_: &std::path::Path, _: Op) {
        super::EVENTS.with_borrow_mut(|s| s.push("stat"));
    }
}
thread_local! {
    static EVENTS: std::cell::RefCell<Vec<&'static str>> = Default::default();
}
mod fs {
    pub struct Metadata;
    impl Metadata { pub fn len(&self) -> u64 { 219 } }
    pub fn metadata(p: &std::path::Path) -> std::io::Result<Metadata> {
        if p.ends_with("no-stat") {return Err(std::io::ErrorKind::NotFound.into())}
        Ok(Metadata)
    }
}
mod exact_store_files {
    pub struct NativeNames;
    impl NativeNames {
        pub fn unlink(n:&mut super::Names,_:&std::path::PathBuf)->std::io::Result<()> {
            n.perform("unlink")
        }
    }
}
#[derive(Default)]
struct Names { fail: &'static str }
impl Names {
    fn perform(&mut self, event:&'static str)->io::Result<()> {
        EVENTS.with_borrow_mut(|s| s.push(event));
        if self.fail==event { return Err(io::ErrorKind::PermissionDenied.into()) }
        Ok(())
    }
    fn arm(&mut self) { self.perform("arm").unwrap(); }
    fn directory(&mut self,_:&Path)->io::Result<()> { self.perform("sync") }
}
mod volume {
    use super::*;
    pub struct Log { pub allocated:u64, pub physical:u64 }
    pub enum Contents { Log(Log), Run }
    pub struct Entry { pub contents:Contents, pub length:Option<u64> }
    #[derive(Default)]
    pub struct Volume {
        pub dir:PathBuf, pub files:BTreeMap<u32,Entry>, pub names:Names,
        pub unlinked:retire::Unlinked, pub seed:&'static str,
    }
    impl Volume {
        pub fn seeded(&self,d:&str)->bool { d==self.seed }
        pub fn seeded_with(&self,d:&str)->bool { d==self.seed }
        pub fn opening(&mut self,_:&str,f:impl FnMut(&mut Names)->io::Result<()>)->io::Result<()> {
            let mut op=f;
            op(&mut self.names)
        }
    }
}
use volume::*;
pub fn run(stock:Option<&[Snapshot]>)->Vec<Snapshot> {
    let mut out=vec![];
    for (seed_id,seed) in ["", "FifthUnlinked", "UnlinkSynced", "IdleKeepsUnlinked", "HeldWithoutUnlinked"].into_iter().enumerate() {
        for fail in ["", "sync", "unlink"] {
            let mut v=Volume {dir:"root/./dir".into(),seed,..Default::default()};
            for (i,size) in [Some(10),None,Some(16<<20),Some((16<<20)+1),Some(0),Some(9)].into_iter().enumerate() {
                v.files.insert(i as u32,Entry{contents:Contents::Run,length:size});
            }
            for (n,allocated,physical) in [(6,42,90),(7,99,25)] {
                v.files.insert(n,Entry{contents:Contents::Log(Log{allocated,physical}),length:Some(1)});
            }
            for (i,op) in [8,1,0,6,7,4,5,5,2,0,3,9,10,11,12,13,14,1,6,3,0,0,0,0,0,4,15,0,12,6,10,0,11,0,13].into_iter().enumerate() {
                v.names.fail=if i%3==0 || i==8 || i==10 || i==12 {fail} else {""};
                let name=if op==15 {"root/dir/no-stat".to_owned()} else {format!("root/dir/r{i}")};
                let result=match op {
                    9=>{v.carried(Path::new("other"),false); Ok(())},
                    10=>{v.carried(Path::new("root//dir/"),false); Ok(())},
                    11=>v.idle_unlinked(),
                    12=>v.rest_unlinked(),
                    13=>v.carry_unlinked(),
                    14=>{v.swept_sync(); Ok(())},
                    15=>v.retire(1,Path::new(&name)),
                    _=>v.retire(op,Path::new(&name)),
                };
                out.push((result.err().map(|e|e.kind()),v.retired(),v.unlinked_bytes(),EVENTS.take()));
                if stock.is_none() {
                    let entry=v.files.get(&if op==15 {1} else {op});
                    let (kind,alloc,phys)=match entry.map(|e|&e.contents) {
                        Some(Contents::Log(l))=>(3,l.allocated,l.physical),
                        Some(Contents::Run)=>(1+u8::from(entry.unwrap().length.is_some()),0,0),
                        None=>(0,0,0),
                    };
                    let length=entry.and_then(|e|e.length).unwrap_or_default();
                    let (error,(c,rows),held,events)=out.last().unwrap();
                    let status=match error {
                        None=>0, Some(io::ErrorKind::PermissionDenied)=>2,
                        Some(io::ErrorKind::NotFound)=>1,_=>unreachable!()
                    };
                    let event_id=|e:&str| match e {"stat"=>1u8,"unlink"=>2,"arm"=>3,"sync"=>4,""=>0,_=>unreachable!()};
                    let attempts=events.iter().fold(0u32,|n,e|10*n+u32::from(event_id(e)));
                    let mut record=vec![op as u8,seed_id as u8,event_id(v.names.fail),kind];
                    for n in [alloc,phys,length] {record.extend(u32::try_from(n).unwrap().to_le_bytes());}
                    record.extend([status,c.unlinked as u8,c.carried as u8,c.synced as u8,c.syncs as u8,c.idles as u8,rows.len() as u8]);
                    record.extend(attempts.to_le_bytes());
                    record.extend(u32::try_from(*held).unwrap().to_le_bytes());
                    record.push(name.len() as u8);
                    record.extend(name.as_bytes());
                    for (leaf,len) in rows {
                        record.extend(u32::try_from(*len).unwrap().to_le_bytes());
                        record.push(leaf.len() as u8);
                        record.extend(leaf.as_bytes());
                    }
                    println!("{}",record.into_iter().map(|n|format!("{n:02x}")).collect::<String>());
                }
                if let Some(reference)=stock {
                    let k=out.len()-1;
                    assert_eq!(reference[k],out[k],"retirement differs at {k}");
                }
            }
        }
    }
    out
}
