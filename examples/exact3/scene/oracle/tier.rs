use exact_scene::*;
use super::{word,random};
use std::fs::OpenOptions;
include!(concat!(env!("TMPDIR"),"/tier_cases.rs"));
fn log()->std::fs::File {
    OpenOptions::new().append(true).create(true).open("tiers.bin").unwrap()
}
fn capture_tier(s:&Snapshot,node:u32,host:Host)->Option<Tier> {
    let v=s.tier(node,host);
    let mut f=log();
    let n=s.item(node).map(|i|i.node);
    let order=s.row::<PaintOrder>(node);
    for value in [0,host as u32,n.map_or(u32::MAX,|n|n.kind),n.map_or(0,|n|n.flags),
                  s.row::<Paint>(node).is_some() as u32,s.row::<ClipRect>(node).is_some() as u32,
                  order.map_or(1,|(p,_)|p.rank as u32),order.map_or(0,|(p,_)|(p.rank as u64>>32) as u32),order.map_or(0,|(p,_)|p.isolated),v.map_or(u32::MAX,|t|t as u32)] {
        word(&mut f,value);
    }
    v
}
fn capture_scope(r:&Revision)->Vec<u32>{
    let answer=r.raising();
    let mut f=log();
    word(&mut f,1);
    word(&mut f,(r.paints.len()+r.clips.len()+r.stacking.len()+r.removals.len()) as u32);
    for x in &r.clips {word(&mut f,11);word(&mut f,x.node);}
    for x in &r.stacking {word(&mut f,9);word(&mut f,x.node);}
    for x in &r.paints {word(&mut f,8);word(&mut f,x.node);}
    for x in &r.removals {word(&mut f,0x80000000|x.table);word(&mut f,x.key as u32);}
    word(&mut f,answer.len() as u32);
    for &x in &answer {word(&mut f,x)}
    answer
}
pub fn harvest() {
    std::fs::write("tiers.bin",[]).unwrap();
    run();
    swift_cases();
    let mut seed=764;
    for _ in 0..24 {
        let mut r=Revision::default();
        for table in [11,3,8,9,8] {
            r.removals.push(Removal::new(random(&mut seed).into(),table));
        }
        r.paints.push(Paint{node:random(&mut seed),..Default::default()});
        r.stacking.push(PaintOrder{node:random(&mut seed),..Default::default()});
        capture_scope(&r);
    }
}

fn swift_cases() {
    let mut f=log();
    let prefix="var raising: [UInt32]";
    let upsert="stacking.map { $0.node }";
    let remove="SceneTable.paintorder.rawValue";
    let raise="if t.rawValue < SceneTier.view.rawValue && has(.paintorder)";
    let minimal=format!("{prefix} {upsert} {remove}\n{raise}");
    for s in [SWIFT.to_owned(),minimal.clone(),minimal.replace(prefix,""),
              minimal.replace(upsert,""),minimal.replace(remove,""),
              minimal.replace(raise,""),minimal.replace(remove,&format!("\n{remove}"))] {
        let line=s.split_once(prefix).and_then(|(_,rest)|rest.lines().next()).unwrap_or_default();
        word(&mut f,2);
        super::bytes(&mut f,s.as_bytes());
        word(&mut f,(line.contains(upsert)&&line.contains(remove)&&s.contains(raise)) as u32);
    }
}
