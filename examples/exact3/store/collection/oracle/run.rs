use crate::{fixture::*, original::PrimaryRecord, vector};
use exact_collection_api::{ordered::Map, Summary, *};
use std::sync::Arc;
/*view*/
/*near*/
struct Side {
    positions: Vec<u32>,
    target: Option<usize>,
}
pub fn cases() {
    let mut rows=Rows::new();
    for i in 0..132u8 {
        let k=format!("id{i}");
        let body=message(&k, f64::from(i));
        let c=&SCHEMA.collections[0];
        let record=PrimaryRecord{identity:Identity{collection:c.id,key:key(&k)},position:c.position(&body).unwrap(),body,stamp:7,generation:9,apart:vec![]};
        let loan=RecordLoan::primary(&record);
        let mut buffer=vec![];
        let h=Held::new(vec![i],record,&mut buffer).unwrap();
        if i==0||i==10||i==100 {
            let mut t=vec![loan.meta.len() as u8];
            for n in loan.meta {t.extend(n.to_be_bytes())}
            t.extend((h.bytes as u32).to_be_bytes());
            vector("held_bytes",&[&t,&loan.bytes,&buffer]);
        }
        rows.insert(vec![i],Arc::new(h));
    }
    let rows=Arc::new(rows);
    for speed in [0.0f64,-0.0,1.0,-1.0] {
        let forward=speed>=0.;
        for flags in 0..4u8 {
            let edge=if flags&1!=0{EdgeState::Filling}else{EdgeState::End};
            let view=View{head:5,anchor:None,low:Edge{cut:Cut::Low,state:edge.clone()},high:Edge{cut:Cut::High,state:edge},forward:flags&2!=0,limited:false,rows:rows.clone(),keys:Arc::default()};
            for (index,before,after) in [(0,1,0),(0,0,1),(131,0,1),(131,0,0),(66,1,1),(66,2,0),(66,0,0),(66,0,2)] {
                let mut d=demand(Anchor::At(rows[&vec![index]].value.at.clone()));
                d.velocity_rows_per_second=speed;
                d.before=before;
                d.after=after;
                vector("run_reuse",&[&speed.to_bits().to_be_bytes(),&[forward as u8,flags,index,before as u8,after as u8,view.reuse(&d).is_some() as u8],&near(&[7,1],forward)]);
            }
        }
        for (before,after) in [(0,0),(5,6),(0,129),(127,128),(256,324),(u32::MAX,0)] {
            let mut demand=demand(Anchor::Start);
            demand.before=before;
            demand.after=after;
            /*aim*/
                target as u32
            };
            for (l,r,limit) in [(0,1,None),(3,9,Some(4)),(257,257,None),(141,245,Some(128))] {
                let sides=[Side{positions:(1..=l).map(|v|v*2-1).collect(),target:limit},Side{positions:(1..=r).map(|v|v*2).collect(),target:limit}];
                let center=0;
                /*sizes*/
                let mut v=vec![forward as u8];
                for n in [before,after,l,r,limit.map_or(u32::MAX,|v|v as u32),side(false,amounts[0]),side(true,amounts[1]),visible[0] as u32,visible[1] as u32,lengths[0] as u32,lengths[1] as u32].into_iter().chain(slots(lengths).copied()){
                    v.extend(n.to_be_bytes())
                }
                vector("run_sizes",&[&v])
            }
        }
    }
}
