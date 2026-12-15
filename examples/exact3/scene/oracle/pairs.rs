extern crate alloc;
#[cfg(scene_images)]
use exact_scene_images as exact_scene;
use exact_scene::*;
const FILE:&str=if cfg!(scene_images){"image_pairs.bin"}else{"pairs.bin"};
use std::cell::{Cell,RefCell};
use std::io::Write;
use std::fs::OpenOptions;
include!(concat!(env!("TMPDIR"),"/private_pairs.rs"));
use private_pairs::PairSeed;
include!(concat!(env!("TMPDIR"),"/pair_cases.rs"));

fn record(t:&Tables,r:&Revision,parents:&[u32],pos:Option<&[(u32,usize)]>,pairs:&[Replace],seed:u32,visits:usize,lookups:Option<&[(u32,Option<usize>)]>) {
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
    let mut f=OpenOptions::new().append(true).create(true).open(FILE).unwrap();
    let mut put=|n:u32|f.write_all(&n.to_le_bytes()).unwrap();
    put(data.len() as u32);
    for n in data {put(n)}
    put(seed); put(visits as u32);
    put(lookups.map_or(u32::MAX,|q|q.len() as u32));
    for &(id,pos) in lookups.unwrap_or_default() {
        put(id);
        put(pos.map_or(u32::MAX,|x|x.min((u32::MAX-1) as usize) as u32));
    }
    put(pairs.len() as u32);
    for p in pairs {put(p.node);put(p.from)}
}
fn collect_from_revision(t:&Tables,r:&Revision,parents:&[u32],pos:Option<&[(u32,usize)]>)->Vec<Replace> {
    let ans=exact_scene::row_pairs::collect_from_revision(t,r,parents,pos);
    record(t,r,parents,pos,&ans,0,usize::MAX,None);
    ans
}
fn collect_from_revision_measured(t:&Tables,r:&Revision,p:&[u32],pos:Option<&[(u32,usize)]>,seed:PairSeed,c:Option<&Cell<usize>>)->Vec<Replace>{
    let ans=private_pairs::collect_from_revision_measured(t,r,p,pos,seed,c);
    let production=collect_from_revision(t,r,p,pos);
    if seed==PairSeed::None {assert_eq!(production,ans);}
    record(t,r,p,pos,&ans,seed as u32,c.map_or(usize::MAX,Cell::get),None);
    ans
}
fn capture_indexed(t:&Tables,r:&Revision,p:&[u32],lookup:&dyn Fn(u32)->Option<usize>)->Vec<Replace>{
    let calls=Cell::new(0);
    let positions=RefCell::new(Vec::new());
    let ans=exact_scene::row_pairs::collect_indexed(t,r,p,&|id|{
        calls.set(calls.get()+1);
        let hit=lookup(id);
        positions.borrow_mut().push((id,hit));
        hit
    });
    let pos=positions.into_inner();
    assert_eq!(calls.get(),pos.len());
    record(t,r,p,None,&ans,0,usize::MAX,Some(&pos));
    ans
}
fn main(){
    std::fs::write(FILE,[]).unwrap();
    run();
    let swapped=|enter|list_scene(1,|items,sides|if enter {
        vec![push_error_row(items,sides,200,1),push_header_row(items,sides,210,1)]
    }else{
        vec![push_header_row(items,sides,100,1),push_error_row(items,sides,110,1)]
    });
    let (held,rev)=make_delta(swapped(false),swapped(true));
    let index=held.items.iter().enumerate().map(|(i,x)|(x.node.node,i)).collect::<Vec<_>>();
    for pos in [None,Some(index.as_slice())] {
        collect_from_revision_measured(&held,&rev,&[1],pos,PairSeed::None,Some(&Cell::new(0)));
    }
    let small=|base,types:[Kind;2]|list_scene(1,|items,sides|{
        let roots=[base,base+10];
        for (id,kind) in roots.into_iter().zip(types) {
            mark_listitem(sides,id);
            items.push(node_item(id,1,Kind::Box,0,&[id+1]));
            items.push(node_item(id+1,1,kind,0,&[]));
        }
        roots.to_vec()
    });
    let (held,rev)=make_delta(small(10,[Kind::Text,Kind::Button]),small(30,[Kind::Button,Kind::Text]));
    collect_from_revision_measured(&held,&rev,&[1],Some(&[(1,0),(10,1),(20,3)]),PairSeed::None,Some(&Cell::new(0)));
    let build=|id|list_scene(1,|items,sides|vec![push_card_row(items,sides,id,1,0)]);
    let (held,rev)=make_delta(build(100),build(200));
    for miss in [None,Some(usize::MAX),Some(2)] {
        capture_indexed(&held,&rev,&[1],&|id|match id {1=>Some(0),100=>Some(1),_=>miss});
    }
    capture_indexed(&held,&rev,&[1],&|_|None);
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
