for count in [0usize,1,255,256,257,2048,2049,8192,65536] {
    let text="\u{200e}".repeat(count);
    let arena=FragmentArena::default();
    let job=Preparation::new(Items::plain(&text),std::rc::Rc::new(vec![TextStyle::default()]),
        Settings::default(),DeterministicShaper::default(),None,&CalcTable::default(),None,arena.clone()).unwrap();
    drop(job);
    let mut queue=arena.release_queue();
    let mut parts=0;
    while queue.drain(1)==1 { parts+=1; }
    emit(&[4,count as u32,parts]);
}
for len in [1,255,256,257,513] {
    let mut job=Preparation::new(Items::plain(&"a".repeat(len)),
        std::rc::Rc::new(vec![TextStyle::default()]),Settings::default(),
        DeterministicShaper::default(),None,&CalcTable::default(),Some(Available::MinContent),
        FragmentArena::default()).unwrap();
    for i in 0..500 {
        let credit=[0,1,2,u32::MAX][i%4];
        let spent=[0,u32::MAX,u32::MAX-1][i%3];
        let mut budget=Budget::new(credit);
        budget.spent=spent;
        let result=job.step(&mut budget);
        let event=match result {
            Poll::Pending=>1,Poll::Ready(Ok(ref p))=>{assert_eq!(p.0.filter,BreakFilter::MinContent);2},
            Poll::Ready(Err(_))=>panic!(),
        };
        emit(&[event,credit,spent,budget.remaining,budget.spent]);
        if result.is_ready() { break; }
        assert!(i<499);
    }
}
