#[test]
fn cd_kept_print() {
    use exact_plan::{builder::PlanBuilder,TypeKind};
    let mut b=PlanBuilder::default();
    let n=b.primitive(TypeKind::Number);
    let list=b.list_with_maximum(n,std::num::NonZeroU32::new(5));
    let t=b.record("Body",&[("a",n),("b",list)]);
    let p=b.plan();
    let mut places=vec![0;p.types.len()];
    let mut out=vec![];
    type_print(p,n,&mut places,&mut out).unwrap();
    type_print(p,t,&mut places,&mut out).unwrap();
    let (types,fields,names)=super::cd_tables(p);
    let value=Value::list(out).to_bytes();
    println!("CDV print {:?} {:?} {:?} {:?} {:?}",types,fields,names,[n.0,t.0],value);
}
