#[test]
fn cd_trace_modules() {
    use exact_plan::builder::PlanBuilder;
    let mut b = PlanBuilder::new(0, 0);
    let n = b.primitive(TypeKind::Number);
    let l = b.list(n);
    let f = b.primitive(TypeKind::Bool);
    let s = b.primitive(TypeKind::String);
    let ty = b.record("Poll", &[("timestamp",n),("marker",n),("sequence",n),
        ("dropped",n),("samples",l),("interrupted",f),("extra",s)]);
    let plan=b.plan();
    let mut full=Samples::default();
    let mut entry=from_module(plan,4,ty,r#"{"poll":{"default":1}}"#).unwrap();
    entry.seq=u64::MAX;
    full.entries.push(entry);
    // The debug test build of Rust panics before changing the row.
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        full.step(0,plan,1.,1.,false,1.)
    })).is_err());
    assert_eq!(full.entries[0].seq,u64::MAX);
    let (types,fields,names)=super::cd_tables(plan);
    println!("CDV schema {} {:?} {:?} {:?}",ty.0,types,fields,names);
    for (i,text) in [
        r#"{"default":{"timestamp":3.25,"marker":-7},"poll":{"default":1.5}}"#,
        r#"{"poll":{"default":1e-4}}"#,
        r#"{"poll":{"default":0}}"#,
        r#"{"poll":{"default":1e400,"default":2}}"#,
        r#"{"poll":{"default":-1}}"#,
        r#"{"poll":{"default":10"#,
        "{\"poll\":{\"default\":\u{a0}+3.5}}",
        "{}"
    ].iter().enumerate() {
        let mut samples=Samples::default();
        let Some(entry)=from_module(plan,4,ty,text) else {
            println!("CDV nopoll {i} {:?}", text.as_bytes());
            continue
        };
        samples.entries.push(entry);
        let mut data:super::Data<true,true,true,true>=super::Data{polls:Some(Box::new(samples)),..Default::default()};
        use super::Book;
        for step in 0..3 {
            if step!=0 { assert_eq!(data.step_poll(0,plan,23.,5.,step==1,31.),Some(4)); }
            let (at,Due::Poll(index))=Book::due(&data).unwrap() else {unreachable!()};
            let value=data.polls.as_ref().unwrap().value(4).unwrap().to_bytes();
            println!("CDV poll {i} {step} {} {index} {:?} {:?}",at.to_bits(),text.as_bytes(),value);
        }
    }
}
