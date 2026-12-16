use exact_plan::{TypeKind,TypesId,builder::PlanBuilder};
use std::num::NonZeroU32;
mod original {
    use super::*;
    include!(env!("ORIGINAL_LIMIT"));
}
mod adapter {
    use super::*;
    use api::ffi as k;
    include!("adapter/limits.rs");
    pub fn check(p:&exact_plan::Plan,t:TypesId,path:&str,why:&str) {
        let expected=super::original::without_carrier(p,t,path,why);
        assert_eq!(without_carrier(p,t,path,why),expected);
    }
}
pub fn run() {
    let mut calls=0u32;
    for limit in [1,9,10,255,65536,u32::MAX] {
        let mut b=PlanBuilder::new(0,0);
        let flag=b.primitive(TypeKind::Bool);
        let bounded=b.list_with_maximum(flag,NonZeroU32::new(limit));
        let optional=b.option(bounded);
        let record=b.record("Shape",&[("other",flag),("words",optional),("last",bounded)]);
        let unbounded=b.list_with_maximum(record,None);
        let nested=b.list_with_maximum(record,NonZeroU32::new(7));
        for t in [flag,bounded,optional,record,unbounded,nested] {
            for path in ["","items","data.é.🛤", &"field".repeat(300)] {
                for why in ["","Needs a carrier","\0インデックス"] {
                    adapter::check(b.plan(),t,path,why);
                    calls+=1;
                }
            }
        }
    }
    println!("{calls}");
}
