    let tuples=c.axes().unwrap();
    c.dials();c.declare();assert!(c.kinds().is_none());
    for i in 0..design.tokens.len(){
        for t in 0..tuples{c.value(i,t);}
        c.unselected(i);
    }
    assert!(c.errors.is_empty(),"{:?}",c.errors);
    let mut x=vec![];let mut out=vec![];
    fn u(d:&mut Vec<u8>,v:u32){d.extend(v.to_le_bytes())}
    fn packet(d:&mut Vec<u8>,s:&[u8]){u(d,s.len() as u32);d.extend(s)}
    fn value(d:&mut Vec<u8>,v:&Option<Value>){
        let mut shape=vec![];let mut nums=vec![];
        match v{
            Some(Value::Inherited(k))=>u(&mut shape,4+*k as u32),
            Some(Value::Color(f))=>{u(&mut shape,1);shape.extend(crate::samples::cfold(f))}
            Some(Value::Length(Length::Px(n)))=>{u(&mut shape,2);nums.extend(n.to_le_bytes())}
            Some(Value::Number(n))=>{u(&mut shape,3);nums.extend(n.to_le_bytes())}
            None=>{}
            _=>unreachable!()
        }
        packet(d,&shape);packet(d,&nums)
    }
    for d in &design.dials{
        let f=match &c.dials[&*d.name.value].1{
            DialValue::Color(f)=>crate::samples::cfold(f),_=>vec![]
        };
        packet(&mut x,&f)
    }
    for i in 0..design.tokens.len(){
        for edges in [&c.refs[i],&c.reads[i]]{
            u(&mut x,edges.len() as u32);
            for j in edges{u(&mut x,*j as u32)}
        }
        for t in 0..tuples{value(&mut x,&c.memo[&(i,t)])}
    }
    TRIALS.take();VISITS.take();
    c.influence(tuples);c.completeness();
    let mut obs=VISITS.take().into_iter();
    for (d,other,reach) in TRIALS.take(){
        if reach.is_empty(){continue}
        u(&mut out,d as u32);
        match other{
            DialValue::Color(f)=>{u(&mut out,0);out.extend(crate::samples::cfold(&f))}
            DialValue::Length(n)=>{u(&mut out,1);out.extend(n.to_le_bytes())}
            DialValue::Number(n)=>{u(&mut out,2);out.extend(n.to_le_bytes())}
            DialValue::Inherited(_)=>unreachable!()
        }
        for i in reach{
            for t in 0..tuples{
                let (j,q,reply)=obs.next().unwrap();
                assert_eq!((i,t),(j,q));
                u(&mut out,i as u32);u(&mut out,t as u32);
                value(&mut x,&reply)
            }
        }
    }
    assert!(obs.next().is_none());
    for edges in &c.used{
        u(&mut out,edges.len() as u32);
        for i in edges{u(&mut out,*i as u32)}
    }
    (x,out,c.errors)
}
thread_local!{
    static TRIALS:std::cell::RefCell<Vec<(usize,DialValue,Vec<usize>)>>=const{std::cell::RefCell::new(vec![])};
    static VISITS:std::cell::RefCell<Vec<(usize,usize,Option<Value>)>>=const{std::cell::RefCell::new(vec![])};
}
