// Harvest the internal operations as well as the final public observations.
// Arguments and callback replies are separate from the expected result.
fn residual_row(op:usize,data:&[u8],bits:u64,answers:&[u64],out:Vec<u8>){
    let mut x=bits.to_le_bytes().to_vec();
    for v in answers{x.extend(v.to_le_bytes());}
    let mut d=vec![];u(&mut d,op+13);u(&mut d,data.len());d.extend(data);u(&mut d,x.len());d.extend(x);u(&mut d,out.len());d.extend(out);
    for b in d{print!("{b:02x}")}println!()
}
fn projected(v:Option<f64>)->Vec<u8>{
    let mut out=vec![];
    if let Some(n)=v{u(&mut out,0);out.extend(n.to_le_bytes())}else{u(&mut out,1)}
    out
}
fn observe(r:&Residual){
    let p=Packet::pack([r]);
    let emit=|op,out|residual_row(op,&p.bytes,0,&[],out);
    emit(2,projected(r.constant()));
    for (op,n) in [(3,r.bare().is_some() as usize),(10,r.atoms()),(11,r.finite() as usize)]{
        let mut bytes=vec![];u(&mut bytes,n);emit(op,bytes)
    }
    let mut positions=vec![];
    for name in r.bases(){
        let index=p.names.iter().find(|(_,s)|s.as_ptr()==name.as_ptr() && *s==name).unwrap().0;
        u(&mut positions,index as usize);
    }
    emit(12,positions);
    emit(13,r.css().into_bytes());
    let calls=std::cell::RefCell::new(Vec::new());
    let val=r.fold(&|name|{
        let v=match name{"space.md"=>Some(16f64),"space.lg"=>Some(20.),"x"=>Some(-2.),_=>None};
        let offset=p.names.iter().find(|(_,s)|s.as_ptr()==name.as_ptr() && *s==name).unwrap().0;
        calls.borrow_mut().push((offset,v));v
    });
    let mut answers=vec![];
    let mut missing=0;
    for (at,v) in calls.into_inner(){
        let mut reply=vec![];u(&mut reply,2);u(&mut reply,at as usize);
        residual_row(14,&p.bytes,0,&answers,reply);
        if let Some(n)=v{answers.push(n.to_bits())}else{missing=1;}
    }
    residual_row(14,&p.bytes,missing,&answers,projected(val));
}
fn residuals(){
    use Residual as R;
    let md=||R::base("space.md");
    let lg=||R::base("space.lg");
    let mut cases=vec![];
    let mut make=|op:usize,data:Vec<u8>,bits:u64,r:R|{
        residual_row(op,&data,bits,&[],Packet::pack([&r]).bytes);cases.push(r);
    };
    for name in ["","x","space.md","space.lg","space.xl","雪"]{make(0,name.as_bytes().to_owned(),0,R::base(name))}
    for v in [0f64,-0.,1.,-2.,4.,24.,1e308,f64::INFINITY]{make(1,vec![],v.to_bits(),R::px(v))}
    let sum=md().plus(lg(),-2.);
    let big=md().times(1e308).times(10.);
    let nan=big.clone().plus(lg().times(1e308).times(10.),-1.);
    let pick=R::pick(vec![md(),lg()],true);
    for (a,b,sign) in [(md(),md(),-1.),(md(),R::px(2.),1.),(md().plus(R::px(2.),1.),R::px(2.),1.),
        (md().times(2.),md(),1.),(md().times(3.),R::px(1.),-1.),(md(),lg(),-1.),(sum.clone(),md(),-1.),
        (pick.clone(),pick.clone(),-1.),(sum.clone(),sum.clone(),2.),(R::px(3.),R::px(1.),-1.),
        (lg(),sum.clone(),1.),(md(),R::base("space.xl"),2.),(md(),md(),0.),(R::px(0.),lg(),0.)]{
        let data=Packet::pack([&a,&b]).bytes;make(4,data,f64::to_bits(sign),a.plus(b,sign))
    }
    for v in [0f64,-1.,1.,2.,3.,0.25,1e308,f64::from_bits(1)]{
        for r in [md(),sum.clone().plus(R::px(4.),1.),R::px(-2.),md().times(0.5)]{
            let data=Packet::pack([&r]).bytes;
            make(5,data.clone(),v.to_bits(),r.clone().times(v));
            if v!=0. {make(6,data,v.to_bits(),r.over(v));}
        }
    }
    for args in [vec![],vec![md()],vec![md(),md()],vec![md(),md().times(2.)],vec![md(),md().plus(R::px(1.),1.)],vec![md(),lg()],vec![R::px(2.),R::px(1.)],
        vec![md(),R::px(20.),R::px(10.),md()],vec![R::px(5.),lg(),md(),R::px(8.)],vec![big.clone(),R::px(20.)],
        vec![nan.clone(),R::px(20.)],vec![md().times(2.),R::px(4.)],vec![pick.clone(),pick.clone(),lg()]]{
        for max in [false,true]{
            make(7+max as usize,Packet::pack(&args).bytes,0,R::pick(args.clone(),max));
        }
    }
    for (a,b,c) in [(R::px(4.),md(),R::px(24.)),(R::px(4.),md().times(3.),R::px(24.)),(R::px(8.),R::base("x"),R::px(18.)),(lg(),md(),pick)]{
        make(9,Packet::pack([&a,&b,&c]).bytes,0,R::clamp(a,b,c))
    }
    cases.extend([big,nan,md().times(2.).plus(R::px(4.),1.),R::pick(vec![md().times(2.),R::px(4.)],true).plus(R::px(1.),1.)]);
    for r in &cases{observe(r)}
}
