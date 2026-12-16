pub fn audit(){
    println!("{} {}",Arm::Core.name(),Arm::Current.name());
    let command=Command::of(&["stage".to_string()]).unwrap();
    println!("{:?} {:?} {}",command,command.template(),command.verb());
    println!("{:?}",String::from(command.run(&[]).err().unwrap()));
    println!("{:?}",String::from(device_core("a.b","a.b").err().unwrap()));
    let value=json!({"processStartUnix":1.,"presentTargetUnix":2.,"launchProxyMs":1000.});
    println!("{:?}",Mark::read(&value,"core","a").unwrap());
    println!("{:?}",mark_in("exact-launch-mark {}\n","a").unwrap().err().map(String::from));
    println!("{} {}",is_identifier("12345678-000000000000ffff"),is_bundle_identifier("a.b"));
    let mut start=0.;
    let result=read(|arm,asked|{
        start+=10.;
        Ok(Mark{product:arm.product().into(),launch:asked.into(),process_start:start,present_target:start+1.,ms:1000.})
    }).unwrap();
    println!("{result} {:?} {:?}",lines_of([0.,1.,2.],&result),not_slower(&result));
    let launches:Vec<_>=schedule().into_iter().enumerate().map(|(i,(round,arm))|Launch{round,arm,asked:"a".into(),
        mark:Mark{launch:"a".into(),product:arm.product().into(),process_start:10.*i as f64,present_target:10.*i as f64+1.,ms:1000.}}).collect();
    admit(&launches).unwrap();
    println!("{} {}",distribution(&[1.;10]),statistics(&launches).unwrap());
    let phone=Phone{xcrun:"true".into(),device:"123".into(),wait:Duration::from_secs(10)};
    println!("{}",String::from(phone.launch("org.example","a").unwrap_err()));
    let dest=destination(Path::new("stage")).unwrap();
    let _=put(&dest,&[crate::product("core"),crate::product("seed")]).unwrap();
    println!("{:?}",fs::read(dest.join("core.app/Hello")).unwrap());
}
