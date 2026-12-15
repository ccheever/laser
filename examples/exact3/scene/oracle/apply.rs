use exact_scene::*;
use super::{word,wide,bytes};
use std::io::Write;
use std::fs::OpenOptions;
include!(concat!(env!("TMPDIR"),"/apply_cases.rs"));

fn log()->std::fs::File {
    OpenOptions::new().append(true).create(true).open("apply.bin").unwrap()
}
fn status<T>(result:&Result<T,String>)->u32 {
    let Err(e)=result else {return 0};
    for (i,s) in ["schema ","a change before","another session","does not follow","whole snapshot removes",
                  "which the scene does not name","outside its revision","is not UTF-8","has two rows",
                  "which is not held","is stale against","without removing it","two records",
                  "is listed more than once","moved to another","has no parent","is listed but has no record",
                  "is its own ancestor","not held;","has no node","ahead of","is gone","is inert","takes no input"].iter().enumerate() {
        if e.contains(s) {return 1+i as u32;}
    }
    panic!("unclassified refusal {e}")
}
struct Snapshot(exact_scene::Snapshot);
impl std::ops::Deref for Snapshot {
    type Target=exact_scene::Snapshot;
    fn deref(&self)->&Self::Target {&self.0}
}
impl Default for Snapshot {
    fn default()->Self {word(&mut log(),0); Self(exact_scene::Snapshot::default())}
}
impl Snapshot {
    fn resolve(&self,t:&Target)->Result<u32,String> {
        let v=self.0.resolve(t);
        let mut f=log();
        word(&mut f,2); wide(&mut f,t.revision);
        for n in [t.node,t.generation,status(&v)] {word(&mut f,n)}
        bytes(&mut f,v.as_ref().err().map_or(&[],|s|s.as_bytes()));
        v
    }

    fn apply(&mut self,r:&Revision)->Result<(),String> {
        let mut f=log();
        word(&mut f,1);
        let mut data=Vec::new();
        let h=r.header;
        for v in [h.session,h.revision,h.base] {wide(&mut data,v)}
        for v in [h.schema,h.generation,h.whole,h.roots,r.nodes.len() as u32,r.removals.len() as u32,
                  r.children.len() as u32,r.texts.len() as u32] {word(&mut data,v)}
        for n in &r.nodes {
            for v in [n.node,n.generation,n.flags,n.children_offset,n.children_count] {word(&mut data,v)}
        }
        for rem in &r.removals {word(&mut data,rem.table);wide(&mut data,rem.key)}
        for &id in &r.children {word(&mut data,id)}
        for text in &r.texts {
            for v in [text.node,text.text_offset,text.text_count] {word(&mut data,v)}
        }
        data.write_all(&r.utf8).unwrap();
        bytes(&mut f,&data);
        let result=self.0.apply(r);
        word(&mut f,status(&result));
        bytes(&mut f,result.as_ref().err().map_or(&[],|s|s.as_bytes()));
        wide(&mut f,self.header.revision);
        let t=self.tables();
        word(&mut f,t.items.len() as u32);
        for item in &t.items {
            let n=item.node;
            let p=self.parent(n.node);
            let order=p.map_or(self.roots(),|id|&self.item(id).unwrap().children)
                       .iter().position(|&id|id==n.node).unwrap();
            let text=self.row::<Text>(n.node);
            for v in [n.node,n.generation,n.flags,p.unwrap_or(0),order as u32,p.is_some() as u32,text.is_some() as u32] {word(&mut f,v)}
            bytes(&mut f,text.map_or(&[],|(_,s)|s.as_bytes()));
        }
        result
    }
}

pub fn harvest() {
    std::fs::write("apply.bin",[]).unwrap();
    run();
    a_walk_the_snapshot_refuses_leaves_nothing_in_flight();
    let mut seed=525;
    let first=Producer::new(1,1).unwrap().next(row_a()).unwrap().unwrap();
    let mut s=Snapshot::default();
    let mut premature=first.clone();
    premature.header.whole=0;
    let _=s.apply(&premature);
    s.apply(&first).unwrap();
    for i in 0..24 {
        let mut r=first.clone();
        r.header.revision=i+2;
        r.nodes[1].flags=super::random(&mut seed)&31;
        match i {
            0=>r.header.schema+=1,
            1=>r.header.generation+=1,
            2=>r.header.revision=1,
            3=>r.removals.push(Removal::new(1,0)),
            4=>r.header.roots=u32::MAX,
            5=>r.utf8[0]=255,
            6=>r.texts.push(r.texts[0]),
            7=>r.nodes.push(r.nodes[0]),
            8=>r.nodes[0].children_count=0,
            9=>r.children[1]=99,
            10=>r.texts[0].node=33,
            11=>r.texts[0].text_count=u32::MAX,
            _=>(),
        }
        let _=s.apply(&r);
        let _=s.resolve(&Target{revision:1,generation:1,node:if i==0 {99} else {4}});
    }
}

include!(concat!(env!("TMPDIR"),"/walk_case.rs"));
struct WalkRecorder {
    producer:Producer, held:Option<Tables>, recorded:Snapshot,
}
impl WalkRecorder {
    fn new()->Self{
        Self{producer:Producer::new(1,1).unwrap(),held:None,recorded:Snapshot::default()}
    }
    fn walked(&mut self,t:Tables)->Result<Option<Revision>,String>{
        let result=self.producer.walked(t.clone());
        let candidate=match &result {
            Ok(Some(r))=>r.clone(),
            Err(_)=>{
                // Recreate the refused proposal without taking it from the
                // tested producer. This fixture has a single acknowledged base.
                let mut p=Producer::new(1,1).unwrap();
                p.next(self.held.clone().unwrap()).unwrap();
                p.acknowledge(&Acknowledgement{session:1,generation:1,revision:1}).unwrap();
                p.next(t.clone()).unwrap().unwrap()
            },
            Ok(None)=>panic!("missing walk")
        };
        let observed=self.recorded.apply(&candidate);
        assert_eq!(observed.as_ref().err(),result.as_ref().err());
        assert_eq!(self.recorded.tables(),self.producer.snapshot().tables());
        if result.is_ok(){self.held=Some(t)}
        result
    }
    fn acknowledge(&mut self,a:&Acknowledgement)->Result<(),String>{self.producer.acknowledge(a)}
    fn snapshot(&self)->&exact_scene::Snapshot{self.producer.snapshot()}
}
