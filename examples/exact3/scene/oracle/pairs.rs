extern crate alloc;
use exact_scene::*;
use std::cell::{Cell,RefCell};
use std::io::Write;
use std::fs::OpenOptions;
include!(concat!(env!("TMPDIR"),"/private_pairs.rs"));
use private_pairs::PairSeed;
include!(concat!(env!("TMPDIR"),"/pair_cases.rs"));

fn record(t:&Tables,r:&Revision,parents:&[u32],pos:Option<&[(u32,usize)]>,pairs:&[Replace],lookups:usize) {
    let mut data=vec![];
    let removed:Vec<_>=r.removals.iter().filter(|x|x.table==Table::Node as u32).map(|x|x.key as u32).collect();
    let mut kids:Vec<u32>=vec![];
    data.extend([r.header.whole,parents.len() as u32,t.items.len() as u32,r.nodes.len() as u32,
                 removed.len() as u32,pos.map_or(0,|p|1+p.len() as u32),0]);
    data.extend(parents);
    for item in &t.items {
        let n=item.node;
        let role=t.sides.roles.get(&u64::from(n.node)).map_or(u32::MAX,|(r,_)|r.role);
        data.extend([n.node,n.generation,n.kind,n.flags,role,kids.len() as u32,item.children.len() as u32]);
        kids.extend(&item.children);
    }
    for n in &r.nodes {
        let role=r.roles.iter().rev().find(|row|row.node==n.node).map_or(u32::MAX,|row|row.role);
        data.extend([n.node,n.generation,n.kind,n.flags,role,kids.len() as u32+n.children_offset,n.children_count]);
    }
    kids.extend(&r.children);
    data[6]=kids.len() as u32;
    data.extend(removed);
    for &(id,index) in pos.unwrap_or_default(){data.extend([id,index as u32])}
    data.extend(kids);
    let mut f=OpenOptions::new().append(true).create(true).open("pairs.bin").unwrap();
    let mut put=|n:u32|f.write_all(&n.to_le_bytes()).unwrap();
    put(data.len() as u32);
    for n in data {put(n)}
    put(lookups as u32);
    put(pairs.len() as u32);
    for p in pairs {put(p.node);put(p.from)}
}
fn collect_from_revision(t:&Tables,r:&Revision,parents:&[u32],pos:Option<&[(u32,usize)]>)->Vec<Replace> {
    let ans=exact_scene::row_pairs::collect_from_revision(t,r,parents,pos);
    record(t,r,parents,pos,&ans,usize::MAX);
    ans
}
fn collect_from_revision_measured(t:&Tables,r:&Revision,p:&[u32],pos:Option<&[(u32,usize)]>,seed:PairSeed,c:Option<&Cell<usize>>)->Vec<Replace>{
    let ans=private_pairs::collect_from_revision_measured(t,r,p,pos,seed,c);
    let production=collect_from_revision(t,r,p,pos);
    if seed==PairSeed::None {assert_eq!(production,ans);}
    ans
}
fn capture_indexed(t:&Tables,r:&Revision,p:&[u32],lookup:&dyn Fn(u32)->Option<usize>)->Vec<Replace>{
    let calls=Cell::new(0);
    let positions=RefCell::new(Vec::new());
    let ans=exact_scene::row_pairs::collect_indexed(t,r,p,&|id|{
        calls.set(calls.get()+1);
        let hit=lookup(id);
        if let Some(i)=hit {positions.borrow_mut().push((id,i));}
        hit
    });
    let mut pos=positions.into_inner();pos.sort();pos.dedup();
    record(t,r,p,Some(&pos),&ans,calls.get());
    ans
}
fn main(){
    std::fs::write("pairs.bin",[]).unwrap();
    run();
    let mut seed=525u32;
    for _ in 0..8 {
        let mut next=||{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            list_scene(1,|items,sides|vec![push_card_row(items,sides,100+seed%100,1,seed&7)])
        };
        let (held,mut rev)=make_delta(next(),next());
        collect_from_revision(&held,&rev,&[1,1],None);
        rev.nodes.push(rev.nodes[0]);
        collect_from_revision(&held,&rev,&[1],None);
    }
}
