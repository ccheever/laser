// The reference uses the upstream PipelineKey declaration and derives its
// total order. The candidate is the byte key used by the Metal overlay.
#![allow(dead_code, unused_imports)]
mod k { include!("abi/gm_resource_tables.rs"); }
mod keys { include!("abi/gm_keys.rs"); }
use std::collections::BTreeMap;
use std::cmp::Ordering;
// PIPELINE_KEY

fn vectors() {
    let map = BTreeMap::from([((1,3),0), ((1,7),1), ((2,5),2)]);
    for shader in 0..=3 {
        for layout in [0,3,5,7,9] {
            for compute in [true,false] {
                let exact = map.get(&(shader,layout));
                let fallback = map.range((shader,0)..=(shader,255)).next().map(|(_,v)|v);
                let expected = exact.or(if compute { fallback } else { None }).copied().unwrap_or(map.len());
                println!("gm_match_library(shader: {shader},layout: {layout},compute: {compute},expected: {expected})");
            }
        }
    }
}

fn main() {
    if std::env::args().len()==1 { return vectors() }
    let mut seed = 0xfb0ced25ca7u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut count = 0;
    let mut last: Option<(([u8;32], PipelineKey),Vec<u8>)> = None;
    for trial in 0..1_000_000 {
        let mut shader=[0;32];
        let mut layout=[0;32];
        for bytes in [&mut shader, &mut layout] {
            for piece in bytes.chunks_exact_mut(8) { piece.copy_from_slice(&next().to_le_bytes()); }
        }
        let compute=next()&1==1;
        let mut other=layout;
        other[trial%32]^=1;
        let sibling=if trial%3==0 {[0;32]} else {shader};
        let pair=(sibling,if trial%3==1 {other} else {layout});
        let map=BTreeMap::from([(pair,0)]);
        let exact=map.get(&(shader,layout));
        let fallback=map.range((shader,[0;32])..=(shader,[255;32])).next().map(|(_,v)|v);
        let expected=exact.or(if compute {fallback} else {None}).copied().unwrap_or(1);
        let mut packed=[0;128];
        assert_eq!(keys::gm_library_key(&pair.0,&pair.1,&mut packed).unwrap(),64);
        assert_eq!(&packed[..32],&pair.0);
        assert_eq!(&packed[32..64],&pair.1);
        assert_eq!(k::gm_resources_library(&mut packed,&shader,&layout,compute).unwrap(),expected,
                   "library {trial} {pair:?} {shader:?} {layout:?} {compute}");

        let mut inputs=[k::GmMinimum::default();5];
        let mut sizes:BTreeMap<(u32,u32),u64>=BTreeMap::new();
        for row in &mut inputs {
            row.group=(next()%3) as u32;
            row.binding=(next()%3) as u32;
            row.bytes=if next()%4==0 {0} else {next()};
            if row.bytes>0 {
                let size=sizes.entry((row.group,row.binding)).or_default();
                *size=(*size).max(row.bytes);
            }
        }
        let before=inputs;
        let n=k::gm_resources_minima(&mut inputs).unwrap() as usize;
        assert_eq!(n,sizes.len(),"minima {trial} {before:?}");
        for (row,((g,b),s)) in inputs.iter().zip(sizes) {
            assert_eq!((row.group,row.binding,row.bytes),(g,b,s),"minimum {trial} {before:?}");
        }

        let names=["","a","a\0","a\0x","v","λ","😀","\u{1}"];
        let mut seal=[0;32];
        if trial%16==1 {seal=shader}
        let vertex=names[trial/128%names.len()];
        let fragment=(trial/64%3!=0).then(||names[trial/384%names.len()]);
        let samples=1 << (trial/32%3);
        let depth=(trial/16%2!=0).then_some(252);
        let mask=next() as u32;
        let fmt=next() as usize;
        let blend=(trial%2==1).then_some(([0,1,2],[3,4,5]));
        let raw=k::GmTargetKey{format:fmt as u64,mask,blend:blend.is_some() as u32,
            src_rgb:0,dst_rgb:1,op_rgb:2,src_alpha:3,dst_alpha:4,op_alpha:5};
        let mut bytes=vec![0;256];
        let num=trial%3;
        let n=k::gm_resources_key(&seal,vertex.as_bytes(),fragment.unwrap_or_default().as_bytes(),
              fragment.is_some(),samples,depth.is_some(),depth.unwrap_or_default(),&[raw;2][..num],&mut bytes).unwrap();
        assert_ne!(n,0,"descriptor {trial}");
        bytes.truncate(n as usize);
        let key=(seal,PipelineKey{vertex:vertex.to_owned(),fragment:fragment.map(str::to_owned),
            samples:samples as usize,depth:depth.map(|x|x as usize),targets:vec![(fmt,mask&15,blend);num]});
        if let Some((previous,mut data))=last {
            let order=previous.cmp(&key);
            assert_eq!(data.cmp(&bytes),order,"ordering {trial} {data:?} {bytes:?}");
            let split=data.len() as u32;
            data.extend_from_slice(&bytes);
            let slot=match order {Ordering::Less=>1,Ordering::Equal=>u32::MAX,Ordering::Greater=>0};
            assert_eq!(k::gm_resources_collect(&data,&[0,split,data.len() as u32]).unwrap(),slot,"insert {trial} {data:?}");
        } else {
            assert_eq!(k::gm_resources_collect(&bytes,&[0,n]).unwrap(),0);
        }
        last=Some((key,bytes));
        count+=1;
    }
    println!("{{\"library_keys\":{count},\"library_queries\":{count},\"minimum_tables\":{count},\"archive_keys\":{count},\"archive_insertions\":{count}}}");
}
