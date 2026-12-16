
#[test]
fn cd_overflow_setting() {
    use exact_plan::builder::PlanBuilder;
    let mut b=PlanBuilder::new(0,0);
    let n=b.primitive(TypeKind::Number);
    let ty=b.record("Poll", &[("sequence",n)]);
    let plan=b.plan();
    let mut full=Samples::default();
    let mut entry=from_module(plan,4,ty,r#"{"poll":{"default":1}}"#).unwrap();
    entry.seq=u64::MAX;
    let before=(entry.value.clone(),entry.next_ms.to_bits());
    full.entries.push(entry);
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        full.step(0,plan,3.,2.,false,2.)
    }));
    let e=&full.entries[0];
    let checked=std::env::var("CD_CHECK_OVERFLOW").unwrap()=="true";
    assert_ne!(checked,cfg!(debug_assertions));
    if checked {
        assert!(result.is_err());
        assert_eq!((e.seq,e.value.clone(),e.next_ms.to_bits()),(u64::MAX,before.0,before.1));
    } else {
        assert_eq!(result.unwrap(),Some(4));
        assert_eq!(e.seq,0);
        assert_eq!(e.value,Value::record(vec![Value::Number(0.)]));
        assert_eq!(e.next_ms,2.+e.period);
    }
    println!("CD_OVERFLOW {checked} {}",e.seq);
}
