use exact_game_physics_core::{*,boundary::*};
fn k(index:u32)->EntityKey{EntityKey{index,generation:0}}
fn data(m:ManifoldKey)->[u32;4]{[m.low.index,m.high.index,m.low_subshape,m.high_subshape]}
pub fn cases(){
    for pending in [0,1]{
        for quota in [0,1,2,3,4,5,7,9,15]{
            for (low,high,i,j) in [(0,0,0,0),(1,4,1,2),(1,4,2,4),(1,5,0,0),(2,2,1,0),(3,0,0,0)]{
                let state=RebuildState{pending,cursor:key(Pair{low:k(low),high:k(high)},i,j),..Default::default()};
                let mut out=vec![];
                let cursor=cold_keys_in(state,quota,|a|[1,2,3].into_iter().map(k).find(|b|*b>=a),
                    |p|{if p.low.index==2{return None;}
                        let n=[4,5].into_iter().find(|&id|id>=p.high.index)?;
                        Some((Pair{high:k(n),..p},[2,3],(n==4).then_some(5)))},
                    |p,(i,j)|if p.high.index==5{None}else{Some((i,j))},&mut out);
                let values=out.into_iter().map(data).flatten().collect::<Vec<_>>();
                println!("pc_cold_test(pending: {}, quota: {quota}, low: {low}, high: {high}, i: {i}, j: {j}, expected: b\"{}\", more: {}, cursor: b\"{}\")",
                    pending!=0,super::bytes(&values),cursor.is_some(),super::bytes(&data(cursor.unwrap_or_default())));
            }
        }
    }
}
