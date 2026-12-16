pub(super) fn limits(command:&Command,unit:Option<&crate::units::Unit>,recorded:&Timings)->Limits {
    let t=recorded.get(timings::identity(command.command.as_str(),unit));
    let mut text=vec![];
    let exclusive:Vec<_>=unit.iter().flat_map(|u|u.exclusive.iter()).map(|r|put(&mut text,r)).collect();
    let mut dst=[0;2];
    let code=lo_dispatch_allowance(unit.and_then(|u|u.hourly_seconds).unwrap_or_default(),
        t.map_or(0.0,|t|t.seconds),t.map_or(0.0,|t|t.build_seconds),
        t.is_some_and(|t|t.evidence==timings::Evidence::Measured),
        unit.is_some_and(|u|u.publishes.is_some()),&text,&exclusive,&mut dst).unwrap();
    hit("limits");
    assert_eq!(code,0,"invalid duration");
    Limits{prepare:Duration::from_nanos(dst[0]),run:Duration::from_nanos(dst[1])}
}

pub(super) fn environment(name:&str,default:impl FnOnce()->Result<usize,String>)->Result<usize,String>{
    let (source,s)=match std::env::var(name) {
        Ok(s)=>(0,s), Err(std::env::VarError::NotPresent)=>(1,String::new()),Err(e)=>(2,e.to_string())
    };
    let mut result=[0];
    let mut dst=vec![0;name.len()+s.len()+32];
    match lo_dispatch_option(source,name.as_bytes(),s.as_bytes(),usize::MAX as u64,&mut result,&mut dst).unwrap(){
        0=>Ok(result[0] as usize),
        1=>default(),
        2=>{dst.truncate(result[0] as usize);Err(String::from_utf8(dst).unwrap())},
        _=>unreachable!()
    }
}
