// Supply deterministic host observations to the original private method.
type Stamp = (u8,u8,u8,u8);
struct Path {
    target: Option<u8>, stamp: Option<Stamp>, bytes: u8,
}
impl Path {
    fn canonicalize(&self)->Result<u8,()> { self.target.ok_or(()) }
    fn exists(&self)->bool { self.target.is_some() }
    fn is_file(&self)->bool { self.exists() }
}
fn stamp(p:&Path)->Option<Stamp> { p.stamp }
fn read(p:&Path)->u8 { p.bytes }
struct File {
    path:Path, target:Option<u8>, stamp:Option<Stamp>, digest:u8, design:bool,
}
struct Walk {
    files:Vec<File>, manifests:Vec<(Path,Option<u8>)>, once:bool, modules:u8, base:Option<()>,
}
impl Walk {
    fn modules(dir:&Path)->u8 { dir.bytes }
}

struct Planned { changed: Vec<(String, String)> }
struct Proposal { design:String }
include!("observed_body.rs");

fn main() {
    let original=Some((0,0,0,1));
    let moved=Some((1,0,0,1));
    let replaced=Some((1,0,0,2));
    let dir=Path{target:None,stamp:None,bytes:1};
    for flags in 0..32u8 {
        for (old,target,prior,now,bytes) in [
            (None,None,None,None,0),
            (None,Some(1),None,original,1),
            (Some(1),None,original,None,0),
            (Some(1),Some(2),original,original,1),
            (Some(1),Some(1),original,original,1),
            (Some(1),Some(1),original,moved,1),
            (Some(1),Some(1),original,moved,2),
            (Some(1),Some(1),original,replaced,1),
            (Some(1),Some(1),None,original,1),
            (Some(1),Some(1),original,None,0),
        ] {
            let file=File{path:Path{target,stamp:now,bytes},target:old,stamp:prior,digest:1,design:flags&1!=0};
            let manifest=Path{target:Some(1),stamp:None,bytes:1};
            let mut w=Walk{files:vec![file],manifests:vec![(manifest,Some((flags>>1)&1))],
                once:flags&4!=0,modules:(flags>>3)&1,base:(flags&16!=0).then_some(())};
            let id=matches!((prior,now),(Some(a),Some(b)) if a.3==b.3);
            let answer=w.fresh(&dir) as u8;
            let updated=w.files[0].stamp!=prior;
            println!("walk\t{flags}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{answer}\t{}",
                (old==target) as u8,old.is_some() as u8,target.is_some() as u8,
                (prior==now) as u8,prior.is_some() as u8,id as u8,(bytes==1) as u8,updated as u8);
        }
    }
    let proposal=Proposal{design:"app".into()};
    for file in ["app","other"] {
        let planned=Planned{changed:vec![(file.into(),"1".into()),("other".into(),"2".into())]};
        for before in 0..3 {
            for after in 0..3 {
                let side=|state,names:&[&str]| match state {
                    0=>None,1=>Some(Some(names.iter().map(|s|s.to_string()).collect())),_=>Some(None),
                };
                let (all,v)=proposal.touched(&planned,side(before,&["2","3","4"]),side(after,&["3"]));
                println!("slot\t{}\t{before}\t{after}\t{}\t{}\t{}\t{}\t{}",
                    (file=="app") as u8,all as u8,v.len(),
                    v.first().map_or("0",String::as_str),v.get(1).map_or("0",String::as_str),v.get(2).map_or("0",String::as_str));
            }
        }
    }
}
