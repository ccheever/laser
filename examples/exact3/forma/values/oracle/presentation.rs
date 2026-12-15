fn presentation(){
    let mut cases=BTreeSet::new();
    for s in ["","a","Inter,  sans-serif","'Inter, Foo', \"SERIF\"","\u{a0}東京, 한글  ",
        "'a' b","a\"b\"","'","a,","a, ,b","''","'a\"'","'\"a'","\"a'b\"","a\\b","a{","}",";","0","-","--","A-B","_name","serif A","a.1","a\t  b", "abc , f(a,b), g((c),d),",") , ( , ) ,",
        "red 1px 1px,blue 0 0 10px","f(a, f(b,c)),  \u{2003} , ()","'a','b', c","1px 2px 3px","((a,b, c","a,b),c","1px 2px rgb(1, 2, 3)"," a , ","\u{3000}\u{3000}"]{cases.insert(s.to_owned());}
    for s in ["system-ui","ui-sans-serif","sans-serif","ui-serif","serif","ui-monospace","monospace","ui-rounded","-apple-system","cursive","fantasy","math","emoji","fangsong","inherit","initial","unset","revert","revert-layer","default"]{
        for name in [s.to_owned(),s.to_uppercase(),format!("'{s}'"),format!("\"{s}\""),format!("Inter,{s}"),format!("{s} x")]{cases.insert(name);}
    }
    for n in [63,64,65]{cases.insert(vec!["Inter";n].join(","));}
    for s in &cases{
        let mut out=vec![];
        match family_names(s){
            Ok(names)=>{u(&mut out,0);for name in names{string(&mut out,&name)}}
            Err(e)=>{u(&mut out,match e.id{"lower-font-family-list"=>1,"lower-font-family-generic"=>2,"lower-font-family-wide"=>3,_=>panic!()});out.extend(e.message.as_bytes())}
        }
        row(8,s,"",out);
        let mut out=vec![];
        for span in shadow::split(s){
            let start=span.as_ptr() as usize-s.as_ptr() as usize;
            u(&mut out,start);u(&mut out,start+span.len());
        }
        row(9,s,"",out);
    }
    for n in [0.,-0.,1.,-1.,2.54,0.1,1e308,1e-300,f64::MIN_POSITIVE,f64::from_bits(1),f64::MAX,f64::MIN,f64::NAN,f64::INFINITY,f64::NEG_INFINITY]{
        row_bytes(10,"",&n.to_le_bytes(),measure::num(n).into_bytes());
    }
    for kind in [Kind::Color,Kind::Length,Kind::Number,Kind::BoxShadow,Kind::TextShadow,Kind::Duration,Kind::Easing,Kind::Type,Kind::Family]{
        row_bytes(11,"",&(kind as u32).to_le_bytes(),kind.name().as_bytes().to_owned());
        for s in [kind.name().to_string(),kind.name().to_uppercase(),format!("{}x",kind.name()),String::new()]{
            let mut out=vec![];u(&mut out,Kind::parse(&s).map_or(9,|k|k as usize));row(12,&s,"",out);
        }
    }
}
