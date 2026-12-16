include!("allowance.rs");

fn allowance_case(i:usize,x:u64) {
    let declared=floating(i,x);
    let mut wall=floating(i+11,x>>3);
    if i%64==4 {wall=f64::NAN}
    let mut build=floating(i+19,x+14);
    if build<0.0 {build=0.0}
    if i%128==3 {wall=f64::INFINITY;}
    let sample=timings::lo_dispatch_sample(wall,build);
    let c=Command{command:"true".into(),..Default::default()};
    let mut u=Unit::default();
    u.hourly_seconds=Some(declared);
    if x&1!=0 {u.publishes=Some("x".into());}
    if x&2!=0 {u.exclusive.push("build:apple-catalogue".into());}
    if x&4!=0 {u.exclusive.push("build:apple-catalogu".into());}
    let expected=Limits::for_row(&c,Some(&u),&sample);
    let got=limits(&c,Some(&u),&sample);
    for (a,b) in [(got.prepare,expected.prepare),(got.run,expected.run)] {
        assert_eq!(a,b,"limits {i} {declared} {wall} {build}");
        assert_eq!(a.as_secs_f64().to_bits(),b.as_secs_f64().to_bits());
    }
    if i<4 {
        let bad=if i%2==0 {f64::NEG_INFINITY} else {-f64::from_bits(1)};
        let (d,w,b)=if i<2 {(1.0,0.0,bad)} else {(bad,bad,0.0)};
        u.hourly_seconds=Some(d);
        let sample=timings::lo_dispatch_sample(w,b);
        assert!(std::panic::catch_unwind(||Limits::for_row(&c,Some(&u),&sample)).is_err());
        assert_eq!(lo_dispatch_allowance(d,w,b,true,false,&[],&[],&mut [0;2]).unwrap(),2);
    }
    let a=Duration::new(x,(x%1000000000) as u32);
    let b=Duration::new(if i%2==0 {x} else {x^2},((x^100)%1000000000) as u32);
    assert_eq!(lo_dispatch_extend(a.as_secs(),b.as_secs(),a.subsec_nanos(),b.subsec_nanos()).unwrap(),b>a);
    const KEY:&str="LO_ORACLE_SETTING";
    let v=match i%11 {
        0=>String::new(),1=>format!("+{x}"),2=>format!("{x}00000000000"),3=>format!("-{x}"),
        4=>format!("{x} "),5=>"0".into(),6=>format!("{x}δ"),7=>format!("00{x}"),
        8=>usize::MAX.to_string(),_=>x.to_string(),
    };
    if i%11==9 { std::env::remove_var(KEY); } else { std::env::set_var(KEY,&v); }
    let default=||if x&1==0 {Ok(42)}else{Err("default".into())};
    assert_eq!(environment(KEY,default),setting(KEY,default),"setting {i} {v}");
}
