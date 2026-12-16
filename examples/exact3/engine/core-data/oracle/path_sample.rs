#[test]
fn cd_path_sample() {
    let mut b=exact_plan::builder::PlanBuilder::new(0,0);
    let ty=b.primitive(TypeKind::Number);
    for name in ["exactTime","exactViewport"] { b.source(name,&[],ty); }
    for (label,name) in [("a","exactTime"),("b","exactViewport"),("c","exactTime"),("d","exactViewport")] {
        b.resource(label,name,&[],ty,None);
    }
    let result=SOURCES(b.plan(),|_|Ok(vec![]),None,vec![],&[],
        Some((|_,_,_|Some(Value::Number(3.)),Default::default())),None,Some(|_,_,_|Some(Value::Number(2.))));
    assert!(result.is_ok());
    let book=result.unwrap();
    assert_eq!(book.host_fact_rows(),[0,2]);
    assert_eq!(book.sampled_rows(),[1,3]);
}
