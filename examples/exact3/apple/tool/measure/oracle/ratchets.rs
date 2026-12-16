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
    sample::outputs();
}

fn put_word(buf:&mut Vec<u8>,s:&str) {
    buf.extend((s.len() as u32).to_le_bytes());
    buf.extend(s.as_bytes());
}
pub fn documents() {
    let template="[hello]\nexecutable_bytes = 32768\nbundle_bytes = 36864\n";
    for input in ["x={executable_bytes=16384,bundle_bytes=4096}".into(),"".into(),template.into(),format!("{template}empty = 0\nsmall = 15360\nboundary = 16384\nlarge = 20480\n"),
        format!("{template}small = 15361\nlarge = 17408\n"),
        format!("[z]\nexecutable_bytes=0\nbundle_bytes=1\n{template}x=11\n"),
        format!("[z]\nexecutable_bytes=16384\nbundle_bytes=4096\n{template}\"rust:abc\"=1024\n"),
        "[hello]".into(), "invalid".into(), "foo=1".into(), "[x]\nexecutable_bytes=0\n".into(),
        format!("{template}n=-1"),format!("{template}n='not a number'"),format!("{template}n=4294967296")] {
        let mut buf=vec![0u8];
        let invalid=match parse_device_limits(&input).map_err(String::from){
            Ok(rows)=>{
                for (name,row) in rows {
                    put_word(&mut buf,&name);
                    buf.extend(row.executable_bytes.to_le_bytes());
                    buf.extend(row.bundle_bytes.to_le_bytes());
                    buf.extend((row.groups.len() as u32).to_le_bytes());
                    for (k,v) in row.groups {put_word(&mut buf,&k);buf.extend(v.to_le_bytes());}
                }
                false
            },
            Err(e) if e.contains("must align")=>{buf[0]=1;buf.extend(e.as_bytes());false},
            Err(_)=>true,
        };
        println!("{}",json!(["limits",input,invalid,buf]));
    }
    let header="applier_lines = 6500\nswift_lines = 8500\n[device.hello]";
    for s in [include_str!("../../ratchets.toml"),header,&format!("{header}\nowed = 12"),
              &format!("{header}\nowed = -1"),&format!("{header}\nextra = 1"),&format!("{header}\na=1\nb=2"),
              "","applier_lines=0\nswift_lines=0\n[device]","applier_lines=1\nswift_lines=1\n[device.other]"] {
        let result=toml::from_str::<Ratchets>(s).ok().map(|r|[r.applier_lines as u64,r.swift_lines as u64,
            r.device.hello.owed.is_some() as u64,r.device.hello.owed.unwrap_or_default()]);
        println!("{}",json!(["config",s,result]));
    }
    for s in ["[[piece]]\npath='engine'","[[piece]]\npath='engine'\ninterim=false",
              "[[piece]]\npath='a'\ninterim='x'\n[[piece]]\npath='engine'\ninterim='y'",
              "piece=[]","piece=[{path='other',interim=''}]","[[piece]]\npath='Engine'\ninterim=42"] {
        let pieces:toml::Value=toml::from_str(s).unwrap();
        let interim=pieces["piece"].as_array().unwrap().iter().any(|p|p["path"].as_str()==Some("engine")&&p.get("interim").is_some());
        println!("{}",json!(["interim",s,interim as u32]));
    }
}
