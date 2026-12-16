// node_of_rows is copied without edits from the reference. Preserve the
// exact reason string without requiring the crate's private Fragment maker.
use super::*;
type Fragment = &'static str;
mod no {
    pub fn malformed(reason: &'static str) -> &'static str { reason }
}
include!(env!("NODE_OF_ROWS"));

pub fn compare() -> (usize,usize) {
    let mut seed = 0x51a7e991u32;
    let mut count = 0;
    let mut accepted = 0;
    for i in 0..1_000_000 {
        let x = next(&mut seed);
        let n = (x % 6) as usize;
        let mut p = Part {id:0,prefab:x&8!=0,params:0,nodes:vec![],paths:vec![],rows:vec![],holes:vec![]};
        for j in 0..n {
            let count = (next(&mut seed)%4) as u16;
            p.nodes.push(Node {key:None, parent:if j==0 {u32::MAX} else {j as u32-1}, first:p.rows.len() as u32,count});
            for _ in 0..count {p.rows.push(Row{column:0,bytes:vec![]});}
            if j>0 {p.paths.push(KeyPath{node:j as u32,path:vec![]});}
        }
        if n>0 {
            match x>>8&15 {
                0=>p.nodes[0].parent=0, 1=>p.nodes[0].first=1, 2=>p.nodes[n-1].count=u16::MAX,
                3=>p.paths.push(KeyPath{node:n as u32,path:vec![]}),
                4=>p.nodes[n-1].parent=u32::MAX,
                5=>p.rows.push(Row{column:0,bytes:vec![]}),
                6=>p.paths.insert(0,KeyPath{node:0,path:vec![]}), _=>{}
            }
        }
        let mut tags=Vec::new();
        let mut holes=Vec::new();
        for j in 0..(x>>16)%10 {
            let y=next(&mut seed);
            let row=if x&32==0 {j/3} else {0};
            let size=y%5;
            let start=tags.len() as u32;
            for _ in 0..size {tags.push((next(&mut seed)>>24)%4);}
            holes.push(k::GsHolePath{row,start,size,ordinal:u32::MAX});
        }
        let original=holes.clone();
        let nodes:Vec<_>=p.nodes.iter().map(|v| k::GsNode{parent:v.parent,first:v.first,count:v.count.into()}).collect();
        let paths:Vec<_>=p.paths.iter().map(|p|p.node).collect();
        let mut plan=vec![k::GsRowPlan::default();p.rows.len()];
        let code=k::gs_layout(&nodes,&paths,p.prefab,&tags,&mut holes,&mut plan).unwrap();
        match node_of_rows(&p) {
            Err(s)=>assert_eq!(code,match s {
                "nodes in creation order, with their rows in order"=>1,
                "every row a node's, key paths by node"=>2,
                "a prefab of one root at node zero, unkeyed"=>3, _=>panic!("{s}")
            },"layout {i} seed {x} {p:?}"),
            Ok(rows)=>{
                accepted+=1;
                assert_eq!(code,0,"layout {i} seed {x} {p:?}");
                let mut cursor=0;
                for (r,node) in rows.into_iter().enumerate() {
                    let first=cursor;
                    while cursor<original.len() && original[cursor].row==r as u32 {cursor+=1;}
                    assert_eq!((plan[r].node,plan[r].begin,plan[r].end),(node,first as u32,cursor as u32),"layout {i} seed {x} {p:?}");
                    let mut expected:Vec<_>=original[first..cursor].iter().zip(0u32..)
                        .map(|(h,j)|(&tags[h.start as usize..(h.start+h.size) as usize],j)).collect();
                    data::shared_sort_by(&mut expected,|a,b|a.cmp(b));
                    for (h,(path,j)) in holes[first..cursor].iter().zip(expected) {
                        assert_eq!((&tags[h.start as usize..(h.start+h.size) as usize],h.ordinal),(path,j),"layout {i} seed {x} {tags:?}");
                    }
                }
            }
        }
        count+=1;
    }
    assert!(accepted>0 && accepted<count);
    (count,accepted)
}
