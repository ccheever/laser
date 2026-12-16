pub fn harvest() {
    for field in 0..3 {
        for ceiling in [0,1,1023,1024,4096,15360,15361,16383,16384,17408,20480,32768,36864] {
            let step=match field {0=>EXECUTABLE_PAGE,1=>BUNDLE_PAGE,_=>component_step(ceiling)};
            let mut v=[32768,36864,15360];
            v[field]=ceiling;
            let input=format!("[hello]\nexecutable_bytes = {}\nbundle_bytes = {}\nsmall = {}\n",v[0],v[1],v[2]);
            println!("{}",json!(["align",field,ceiling,step,parse_device_limits(&input).is_ok(),sample::rounded(ceiling,step)]));
        }
    }
    for (exe,bundle,limit_e,limit_b) in [
        (31744,64512,32768,65536),(15361,60417,32768,65536),(16385,32768,16384,32768),
        (16384,32769,16384,32768),(16384,32768,16384,32768),(16384,61440,32768,65536),
        (16385,61441,32768,65536),(0,0,32768,65536),(1,1,3866624,3862528),(32769,65537,32768,65536)] {
        let measured=Ledger::from([("rust:fixture".into(),exe),("resource:plan".into(),bundle-exe)]);
        let limit=ProductLimit{executable_bytes:limit_e,bundle_bytes:limit_b,groups:measured.clone()};
        let result=check_size("hello",&measured,&Sizes{executable_bytes:exe,bundle_bytes:bundle},&limit);
        for (i,(field,cap,_)) in limit.totals().iter().enumerate() {
            let advice=result.advice.iter().find(|s|s.contains(field));
            let next=advice.map(|s|s.split("ceiling to ").nth(1).unwrap().split_whitespace().next().unwrap().parse::<u64>().unwrap());
            let status=if next.is_some(){2}else{u32::from(result.failures.iter().any(|s|s.contains(field)))};
            println!("{}",json!(["size",i,([exe,bundle][i]),cap,status,next.unwrap_or_default()]));
        }
    }
    for (owed,interim,n) in [(None,true,4118864),(None,false,0),(Some(3781968),true,4118864),
                            (Some(3781968),false,1),(Some(5),true,5),(Some(0),false,u64::MAX)] {
        let (tag,mag)=match byte_debt(owed,interim,n) {
            Err(_)=>(1,0),
            Ok(Value::Null)=>(0,0),
            Ok(v)=>{let debt=v["debt"].to_string().parse::<i128>().unwrap();(if debt<0{3}else{2},debt.unsigned_abs() as u64)}
        };
        println!("{}",json!(["debt",owed.is_some(),interim,owed.unwrap_or_default(),n,tag,mag]));
    }
    for name in NON_APPLIER.iter().copied().chain(["Hello.swift","App.Swift",".swift","Not.swift.txt","a.swift",""]) {
        let scope=if !name.ends_with(".swift") || std::path::Path::new(name).extension().is_none(){0}
            else if NON_APPLIER.contains(&name){1}else{2};
        println!("{}",json!(["scope",name,scope]));
    }
    for text in ["","a","\n","one\r\ntwo\n","\r","\n\n","Ω\n猫"] {
        println!("{}",json!(["lines",text,text.lines().count()]));
    }
    let mut evidence=json!({"hello":{"executable_bytes":1,"bundle_bytes":1,"ledger":{(ledger::UNOWNED):1}},
                            "reference":{"executable_bytes":1,"bundle_bytes":1,"ledger":{(ledger::UNOWNED):1}}});
    let failure=check(&mut evidence,&["hello","reference"]).map_err(String::from).err().unwrap_or_default();
    let mut totals=[0,0];
    for item in std::fs::read_dir(root().join("apple/swift")).unwrap() {
        let p=item.unwrap().path();
        if p.extension().is_some_and(|s|s=="swift"){
            let count=std::fs::read_to_string(&p).unwrap().lines().count();
            totals[1]+=count;
            if !NON_APPLIER.contains(&p.file_name().unwrap().to_str().unwrap()){totals[0]+=count}
        }
    }
    let r:Ratchets=toml::from_str(include_str!("../../ratchets.toml")).unwrap();
    let mask=2*u32::from(failure.contains("applier has"))+4*u32::from(failure.contains("Swift has"));
    assert_eq!(evidence["ratchets"]["pass"],mask==0);
    println!("{}",json!(["check",0,totals[0],totals[1],r.applier_lines,r.swift_lines,mask]));
    sample::rows();
}
