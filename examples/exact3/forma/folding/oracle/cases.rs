use crate::folding_wire as pack;
fn public_cases(){
    for s in ["".to_string(),"x".repeat(1023),"e".repeat(1024),"雪".repeat(342),format!("{}💡{}","a".repeat(957),"x".repeat(65)),"x".repeat(1025)]{
        row(0,s.as_bytes(),&[],bounded_words(s.clone()).as_bytes())
    }
    for (line,col,id,msg) in [(0,1,"",""),(u32::MAX,0,"forma-x","hi: 🌈"),(12,455,"id","two\nlines")]{
        let d=Diagnostic::new(id,msg,line,col);
        let mut b=vec![];diagnostic(&mut b,&d);row(1,&b,&[],d.to_string().as_bytes())
    }
    for s in ["x".repeat(4095),"x".repeat(4096),"x".repeat(4097),"(".repeat(32),"(".repeat(33),String::new(),format!("'{}'","(".repeat(33))]{
        let mut b=vec![within_bounds(&s) as u8];
        match over_name(&s){
            Some((id,msg))=>{assert_eq!(id,"forma-value-size");u(&mut b,2);b.extend(msg.as_bytes())}
            None=>u(&mut b,0)
        }
        row(2,s.as_bytes(),&[],&b)
    }
    for (styles,lens) in [(vec![],vec![]),(vec![("title1","alias"),("t20",""),("9",""),("","λ"),("雪",""),("a/","a"),("x:",""),("a２","a"),("a","a")],vec!["hairline","","a"])]{
        let mut b=vec![];
        for n in Vocab::named_lengths(styles.iter().copied(),lens.iter().copied()){string(&mut b,&n)}
        row(3,&pack::names(&styles,&lens),&[],&b)
    }
    for (name,role) in [("Foo",None),("BaR",Some("Canvas")),("-exact--exact-A",Some("-exact-B")) ,("n",Some("-EXACT-B")),("-exact-",Some("")),("-exact-",Some("Other"))]{
        for line in [name,"foo","Bar","canvas","A","B","-EXACT-B","-exact-a","-exact-",""]{
            let mut x=vec![];string(&mut x,name);if let Some(r)=role{x.extend(r.as_bytes())}
            row(4+role.is_some() as u32,line.as_bytes(),&x,&[exports_names(line,name,role) as u8])
        }
    }
}
fn ratio_cases(){
    let mut inputs=BTreeSet::new();
    for s in ["","#","#03","#11223","1234567","#1122334","#112233445","#112233ff","#zz0000","#0x0000","#+a+b+f","#0000-0","#00000+","#00é00","#00000/","#00000:","#00000`","#00000g","#0000fF","#000000FE","#00000000","#737874","#767676","#000000","#ffffff","#ffffff00","#fedcba88"]{
        inputs.insert((s.to_owned(),"#ffffff".into()));
        inputs.insert(("#555555".into(),s.to_owned()));
    }
    for i in 0..=255u8{
        inputs.insert((format!("#{i:02X}0a0b{i:02x}"),format!("#Ff{i:02x}01ff")));
        inputs.insert((format!("#{i:02x}{i:02x}{i:02x}"),"#000000".into()));
    }
    let mut diff=0;let mut max=0;let mut absolute=0.0f64;
    for (a,b) in &inputs{
        let expected=ratio(a,b).unwrap_or(0.);
        let actual=platform_ratio(a,b).unwrap_or(0.);
        if expected!=actual{
            diff+=1;max=max.max(actual.to_bits().abs_diff(expected.to_bits()));absolute=absolute.max((actual-expected).abs());
        }
        row(6,a.as_bytes(),b.as_bytes(),&expected.to_le_bytes());
    }
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"),"/ratio.json"),format!(r#"{{"inputs":{},"different":{diff},"max_ulp":{max},"max_abs":{absolute}}}"#,inputs.len())).unwrap()
}
fn half(s:&str)->Half{
    if let Some(exact_color::Parsed::Legacy(c,_))=exact_color::parse(s){Half::legacy(c)}else{panic!()}
}
fn pairs(b:&mut Vec<u8>,pair:&[String;2]){for s in pair{string(b,s)}}
fn role(name:&str,system:bool,a:&str,b:&str)->Role{
    Role{name:name.into(),system,fallback:[a.into(),b.into()],accent:false}
}
fn schema()->Vocab{
    Vocab{roles:vec![
        role("Canvas",true,"#fff","black"),role("Canvas",true,"#abc","#eee"),
        role("x",false,"rgba(17, 23, 98, 0.5)","oklch(0.6 0.1 55)"),
        role("AccentColor",true,"#111111","#eeeeee"),role("label",false,"#fefefe","#999999"),
        role("Broken",true,"","??")],named_lengths:["-exact-body","-exact-title1","-exact-title-1","-apple-system-body","-exact-hairline"].map(String::from).into(),..Default::default()}
}
