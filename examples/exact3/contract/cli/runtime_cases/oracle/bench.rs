mod scene {
    include!("abi/scene.rs");
}
use std::{hint::black_box, time::Instant};

#[inline(never)]
fn rust(nodes:&[u32], children:&[u32], dst:&mut [u32])->bool{
    if nodes.len()%6 != 0 || dst.len()<3 { return false }
    let Some(list)=nodes.chunks_exact(6).find(|n| n[2]==2) else{return false};
    let Some(detail)=children.get(list[1] as usize+1) else{return false};
    let Some(row)=nodes.chunks_exact(6).find(|n| n[0]==*detail) else{return false};
    dst[..3].copy_from_slice(&[list[4],row[3],row[5]]);
    true
}
fn main(){
    let (nodes,children,expected)=include!("scene_data.rs");
    let mut dst=[0;3];
    for pair in 0..8 {
        for i in 0..2 {
            let k=(pair+i)%2==0;
            let start=Instant::now();
            for _ in 0..1_000_000 {
                let (rows,edges)=(black_box(&nodes[..]),black_box(&children[..]));
                let ok=if k {scene::cli_runtime_scene(rows,edges,&mut dst).unwrap()}
                       else {rust(rows,edges,&mut dst)};
                assert!(ok);
                assert_eq!(black_box(dst),expected);
            }
            let ns=start.elapsed().as_nanos();
            if pair>0 {println!("{pair},{},{ns}",if k{"k"}else{"rust"});}
        }
    }
}
