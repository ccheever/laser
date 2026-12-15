#[test]
fn cd_audit_edges() {
    use exact_plan::{builder::PlanBuilder, TypeKind, Value};
    use crate::{host_facts as h, polls::{Samples, Entry}};
    fn project(p: &exact_plan::Plan, f: &h::HostFacts) -> Option<Vec<u8>> {
        h::project(p,&p.resources[0],f).map(|v|v.to_bytes())
    }
    for (id,kind,missing,n) in [(1,TypeKind::Number,false,1),(2,TypeKind::Number,false,0),
        (3,TypeKind::String,true,0),(4,TypeKind::String,false,1),(5,TypeKind::String,false,2)] {
        let mut b=PlanBuilder::new(0,0);
        let elem=b.primitive(kind);
        let list=b.list_with_maximum(elem,std::num::NonZeroU32::new(1));
        let ty=b.record("D",&[("interpreted",list)]);
        b.source("exactDelivery",&[],ty);
        b.resource("facts","exactDelivery",&[],ty,None);
        let mut p=b.plan().clone();
        if missing {p.types[list.0 as usize].elem=None;}
        let mut f=h::HostFacts::default();
        f.delivery.interpreted=vec!["foo".into();n];
        println!("EDGE {id:02} {:?}",project(&p,&f));
    }
    for depth in [32,31] {
        let mut b=PlanBuilder::new(0,0);
        let s=b.primitive(TypeKind::String);
        let mut ty=b.primitive(TypeKind::Number);
        for i in 0..=depth {ty=b.record(&format!("R{i}"),&[("f",ty)]);}
        let key=b.constant(&Value::str("s"));
        b.source("exactSurface",&[s],ty);
        b.resource("screen","exactSurface",&[key],ty,None);
        let p=b.plan();
        let text="{\"f\":".repeat(depth)+"{}"+&"}".repeat(depth);
        let mut f=h::HostFacts::default();
        f.surfaces.insert("s".into(),text.clone());
        let id=if depth==32 {6} else {8};
        println!("EDGE {id:02} {:?}",project(p,&f));
        println!("EDGE {:02} {}",id+1,h::validate_surface_record(p,"s",&text));
    }
    let mut b=PlanBuilder::new(0,0);
    let s=b.primitive(TypeKind::String);
    let n=b.primitive(TypeKind::Number);
    let ty=b.record("S",&[("a",s),("b",n)]);
    let key=b.constant(&Value::str("s"));
    b.source("exactSurface",&[s],ty);
    b.resource("screen","exactSurface",&[key],ty,None);
    let p=b.plan();
    let mut f=h::HostFacts::default();
    let text=r#"{"a":"\u+041"}"#;
    f.surfaces.insert("s".into(),text.into());
    println!("EDGE 10 {} {:?}",h::validate_surface_record(p,"s",text),project(p,&f));
    for size in [h::MAX_SURFACE_BYTES,h::MAX_SURFACE_BYTES+1] {
        let text=format!("{{\"a\":\"{}\"}}","z".repeat(size-8));
        assert_eq!(text.len(),size);
        println!("EDGE 11_val_{size} {}",h::validate_surface_record(p,"s",&text));
        f.surfaces.insert("s".into(),text);
        let bytes=project(p,&f);
        println!("EDGE 11_proj_{size} {:?}",bytes.map(|v|(v.len(),v.iter().fold(0u64,|s,&b|s.wrapping_mul(31).wrapping_add(b.into())))));
    }
    let mut b=PlanBuilder::new(0,0);
    let n=b.primitive(TypeKind::Number);
    let flag=b.primitive(TypeKind::Bool);
    let list=b.list(n);
    let rec=b.record("A",&[("activities",list),("frequentPushesEnabled",flag),("linked",flag)]);
    let ty=b.option(rec);
    b.source("exactActivities",&[],ty);
    b.resource("facts","exactActivities",&[],ty,None);
    f.activities_linked=true;
    println!("EDGE 12 {:?}",project(b.plan(),&f));
    f.activities_json=Some(r#"{"activities":[1],"frequentPushesEnabled":false,"linked":false}"#.into());
    println!("EDGE 13 {:?}",project(b.plan(),&f));
    let mut b=PlanBuilder::new(0,0);
    let s=b.primitive(TypeKind::String);
    let list=b.list(s);
    let ty=b.record("X",&[("xs",list)]);
    let key=b.constant(&Value::str("s"));
    b.source("exactSurface",&[s],ty);
    b.resource("screen","exactSurface",&[key],ty,None);
    let mut p=b.plan().clone();
    p.types[list.0 as usize].elem=None;
    f.surfaces.insert("s".into(),r#"{"xs":[]}"#.into());
    println!("EDGE 14 {:?}",project(&p,&f));
    let mut b=PlanBuilder::new(0,0);
    let n=b.primitive(TypeKind::Number);
    let ty=b.record("P",&[("timestamp",n),("marker",n),("sequence",n)]);
    for marker in [Some(f64::INFINITY),None,Some(-0.),Some(f64::NEG_INFINITY),Some(f64::NAN)] {
        let mut samples=Samples{entries:vec![Entry{resource:7,ty,period:10.,next_ms:5.,seq:0,marker,value:Value::NONE}]};
        let result=samples.step(0,b.plan(),5.,5.,false,5.);
        let e=&samples.entries[0];
        println!("EDGE 16_{marker:?} {result:?} {} {} {:?}",e.seq,e.next_ms.to_bits(),e.value.to_bytes());
    }
}
