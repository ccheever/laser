fn wire_output(size: SizeCheck)->Vec<u8>{
    let mut failures=Vec::new();
    for s in size.failures {put_word(&mut failures,&s)}
    let mut expected=(failures.len() as u32).to_le_bytes().to_vec();
    expected.extend(failures);
    for s in size.advice {put_word(&mut expected,&s)}
    expected
}
fn encode_limits(table:&BTreeMap<String,ProductLimit>)->Vec<u8>{
    let mut out=vec![0];
    for (name,limit) in table {
        put_word(&mut out,name);
        out.extend(limit.executable_bytes.to_le_bytes());
        out.extend(limit.bundle_bytes.to_le_bytes());
        out.extend((limit.groups.len() as u32).to_le_bytes());
        for (key,value) in &limit.groups{put_word(&mut out,key);out.extend(value.to_le_bytes())}
    }
    out
}
fn product_wire(app:&str,groups:&Ledger,exe:u64,bundle:u64)->Vec<u8>{
    let mut v=vec![];put_word(&mut v,app);
    v.push(7);v.extend(exe.to_le_bytes());v.extend(bundle.to_le_bytes());
    let mut b=vec![];
    for (key,value) in groups {put_word(&mut b,key);b.extend(value.to_le_bytes())}
    v.extend((b.len() as u32).to_le_bytes());v.extend(b);
    v
}
pub fn differential(n:usize) {
    use crate::k;
    let mut seed=1191u64;
    let mut count=0;
    let mut fixed=String::new();
    let mut tape=vec![0u32;16*256];
    let mut text=vec![0u8;4096];
    let mut out=vec![0u8;8192];
    let mut scratch=[0u64;4];
    let mut cases=0;
    for i in 0..n {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let exe=[16384,32768,0,1,32769,16383,49152,65536][i%8];
        let a=seed%60000;
        let b=a+seed%8192;
        let key=format!("rust:fixture{}",seed%256);
        let app=if i%7==0{"other"}else{"hello"};
        let measured=Ledger::from([(key.clone(),a),("resource:plan".into(),b-a)]);
        let limits=BTreeMap::from([("hello".to_owned(),ProductLimit{executable_bytes:32768,bundle_bytes:40960,groups:Ledger::from([(key.clone(),32768),("resource:plan".into(),8192)])}),
            ("alpha".into(),ProductLimit{executable_bytes:16384,bundle_bytes:8192,groups:Ledger::new()})]);
        let table=encode_limits(&limits);
        let mut products=product_wire(app,&measured,a,b);
        let mut expected=match product_limit(&limits,app){
            Ok(limit)=>check_size(app,&measured,&Sizes{executable_bytes:a,bundle_bytes:b},limit),
            Err(e)=>SizeCheck{failures:vec![String::from(e)],advice:vec![]},
        };
        if i%5==0 {
            products.extend(product_wire("alpha",&measured,a,b));
            let r=check_size("alpha",&measured,&Sizes{executable_bytes:a,bundle_bytes:b},&limits["alpha"]);
            expected.failures.extend(r.failures);expected.advice.extend(r.advice);
        }
        let answer=wire_output(expected);
        let width=k::at_measure_assess(&table,&products,&mut out).unwrap();
        assert_eq!(width,answer.len() as i64,"product {i} {table:?} {products:?} {answer:?}");
        assert_eq!(&out[..width as usize],answer,"product {i} {table:?} {products:?}");
        if i<12 {fixed+=&json!([table,products,answer]).to_string();fixed+="\n"}
        cases+=1;
        let end=if i%2==0{"\r\n"}else{"\n"};
        let c=format!("[hello]{end}executable_bytes={exe}{end}bundle_bytes=40960{end}\"{key}\"={}",seed%1024*1024);
        let input=match i%17 {
            0=>format!("{c}\n\"{key}\"=1"),1=>format!("x={seed}"),2=>format!("{c}\na=[1,[2]]"),
            3=>String::new(),4=>format!("[a]\n# {seed}"),5=>format!("{c}\ns=-1"),6=>format!("{c}\nu=0x400"),
            7=>format!("{c}\n# {}",char::from((i/17)as u8)),_=>c
        };
        let size=k::at_measure_limits(input.as_bytes(),&mut tape,&mut text,&mut out).unwrap();
        let answer=match parse_device_limits(&input).map_err(String::from){
            Ok(rows)=>Some(encode_limits(&rows)),
            Err(e) if e.contains("must align")=>{let mut v=vec![1];v.extend(e.as_bytes());Some(v)},
            Err(_)=>None
        };
        if let Some(v)=answer{
            assert_eq!(size,v.len() as i64,"limits {i} {input:?}");assert_eq!(&out[..size as usize],v,"limits {i} {input:?}")
        }else{assert_eq!(size,-4294967298,"limits {i} {input:?}")}
        let config=format!("applier_lines={a}{end}swift_lines={b}{end}[device.hello]{end}{}",match i%8{
            0=>"".into(),1=>"owed=-1".into(),2=>"unknown=true".into(),3=>"owed=[]".into(),_=>format!("owed={a}")
        });
        let status=k::at_measure_config(config.as_bytes(),&mut tape,&mut text,&mut scratch).unwrap();
        match toml::from_str::<Ratchets>(&config){
            Ok(r)=>{assert_eq!(status,0,"config {i} {config:?}");
                assert_eq!(scratch,[r.applier_lines as u64,r.swift_lines as u64,r.device.hello.owed.is_some() as u64,r.device.hello.owed.unwrap_or_default()])}
            Err(_)=>assert_eq!(status,1,"config {i} {config:?}")
        }
        let chosen=if i%3==0{"engine"}else{"Engine"};
        let extra=if i%2==0{"interim=false"}else{""};
        let doc=format!("[[piece]]{end}path='item{a}'{end}[[piece]]{end}path='{chosen}'{end}{extra}");
        let pieces:toml::Value=toml::from_str(&doc).unwrap();
        let expected=pieces["piece"].as_array().unwrap().iter().any(|p|p["path"].as_str()==Some("engine")&&p.get("interim").is_some());
        assert_eq!(k::at_measure_interim(doc.as_bytes(),&mut tape,&mut text).unwrap(),expected as u32,"interim {i} {doc:?}");
        let leaf=match i%5{0=>"App.swift".into(),1=>"file.swift.bak".into(),2=>".swift".into(),_=>format!("X{a}.swift")};
        let scope=if std::path::Path::new(&leaf).extension().is_some_and(|ext|ext=="swift"){1+(!NON_APPLIER.contains(&leaf.as_str()))as u32}else{0};
        assert_eq!(k::at_measure_scope(leaf.as_bytes()).unwrap(),scope,"scope {leaf:?}");
        assert_eq!(k::at_measure_lines(input.as_bytes()).unwrap(),input.lines().count() as u64,"lines {input:?}");
        count+=1;
    }
    std::fs::write("assess-fixed.jsonl",fixed).unwrap();
    println!("assess {cases}\nlimits {count}\nconfig {count}\ninterim {count}\nscope {count}\nlines {count}");
}
