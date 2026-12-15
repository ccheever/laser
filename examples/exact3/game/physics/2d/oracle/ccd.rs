fn prefix(left:f32,mut clear:impl FnMut(f32)->Result<bool,StepError>)->Result<f32,StepError>{
    %loop%
}
pub(super) fn probe_ccd(){
    use super::Words;
    for h in [0.,0.1,1.,2.]{
        let mut b=Body::default();
        b.p=V::new(0.5,2.);
        b.prescribed_linear=V::new(-1.,0.);
        b.spin=-2.;
        b.v=V::new(3.,-2.);
        let at=V::new(3.,-1.);
        case!("carrier",[b.prescribed_linear,at,b.origin(),b.spin],[carrier_rate(&b,at)]);
        let (v,w)=displacement(&b,h).unwrap();
        case!("displacement",[b.p,b.v,b.spin,h],[true,xy(v),w]);
    }
    for threshold in [0.,1.,0.01,0.5,0.75,0.001,0.9375] {
        let mut log=Vec::new();
        let result=prefix(1.,|dt|{log.push((dt,dt<=threshold)); Ok(dt<=threshold)}).unwrap();
        let (mut stage,mut left,mut yes,mut no)=(0u32,0u32,0f32,0f32);
        for (i,&(dt,ok)) in log.iter().enumerate(){
            let old=(stage,left,yes,no);
            if ok {yes=dt;} else {no=dt;}
            if stage==0 && ok {no=dt;}
            let next=if i+1==log.len() {stage=3;left=0;result}
            else {
                (stage,left)=match (stage,ok){(0,_) => (1,24),(1,true)=>(2,7), _ => (stage,left-1)};
                log[i+1].0
            };
            case!("bracket",[old.0,old.1,old.2,old.3,dt,ok],[stage,left,yes,no,next]);
        }
    }
    for (a,b,error) in [(-1f32,0.,1.),(0.,-1.,1.),(0.,0.,0.),(0.,0.,0.01),(1.,4.,9.),(1.,4.,9.01)]{
        case!("clearance",[a,b,error],[%gap%]);
    }
    for i in 0..32 {
        let eps=1e-5f32;
        let sigma=[0f32,0.2,1.,-1.][i%4];
        let room=[0f32,0.5,1.,2.][(i/2)%4];
        let beta=[0f32,1.,-0.01,1e-8,0.25][i%5];
        let (left,allowance,slop)=(1f32,0.6f32,0.25f32);
        let (owes_impact,segment)=(i%7==1,i%6==1);
        let clear=(||{
            %clear%
            false
        })();
        case!("clear_path",[beta,sigma,left,eps,room,allowance,slop,owes_impact,segment],[clear]);
        let prescribed_roots=i%2==0;
        let turning=if i%3==0 {0f32}else{1.};
        let mut time=if i%4==0 {0f32}else{0.1};
        let mut tiny=i%7==2;
        let (straight,remain,advances,budget)=(0.025f32,1f32,(i%5) as u32,4u32);
        let original=(time,tiny);
        let out=(||{
            %advance%
            (false,time,tiny)
        })();
        case!("search_step",[prescribed_roots,turning,original.0,sigma,room,beta,straight,remain,advances,budget,original.1],[out.0,out.1,out.2]);
    }
}
