fn marks_cases(){
    use crate::{Op,Vocab,export_dials as d};
    let src=include!("dial_design.rs");
    let f=crate::check(src,&Vocab::default()).unwrap();
    let under=["dark-style"];
    let modes=(0..f.tuples).map(|k|d::modes_of(&f,k)).collect::<Vec<_>>();
    let set=|name:&str,when:Vec<(String,String)>,value:&str|Op::SetToken{name:name.into(),when,value:value.into(),at:None,comment:None};
    let dial=Op::SetDial{name:"accent".into(),value:"#ff0000".into()};
    for ops in [vec![dial.clone()],vec![set("accent.fill",vec![],"red")],
        vec![set("accent.soft",vec![],"light-dark(accent, red)"),set("surface.page",vec![],"red")],
        vec![set("accent.fill",vec![("dark-style".into(),"dim".into())],"red")],
        vec![set("accent.fill",vec![("dark-style".into(),"absent".into())],"red")],
        vec![set("unknown",vec![],"red"),dial,set("accent.fill",vec![],"accent"),set("accent.soft",vec![],"red")]]{
        let s=crate::samples::projection::marks(&f,&ops,&under,&modes);
        let (changes,pins)=d::marks_of(src,&ops,&Vocab::default()).unwrap();
        let mut out=vec![];
        for (i,op) in ops.iter().enumerate(){
            match op{
                Op::SetDial{name,..} if changes.iter().any(|c|c.dial==*name)=>{word(&mut out,1);word(&mut out,i)}
                Op::SetToken{name,when,..}=>if let Some(pin)=pins.iter().find(|p|p.token==*name&&p.when==*when){
                    word(&mut out,2);word(&mut out,i);word(&mut out,pin.follows.len());
                    for w in &pin.follows{field(&mut out,w.as_bytes())}
                }
                _=>{}
            }
        }
        record(16,&s,&[],&out)
    }
    for value in ["lift","???","Accent","accentx"]{
        let raw=projection::offers(&f,&[(value.into(),true,Some("red".into()))]);
        record(17,&raw,&[],&[0;8])
    }
    let decl=f.design.tokens.iter().find(|t|t.name.value=="accent.fill").unwrap();
    for (a,b) in [(Some("red"),Some("#ff0000")),(Some("blue"),Some("red")),(None,Some("blue")),(None,None),(Some("bad"),Some("bad")),(Some("light-dark(red,blue)"),Some("red"))]{
        let input=[a,b].map(|v|("accent".into(),v.is_some(),v.map(str::to_owned)));
        let s=projection::offers(&f,&input);
        let r=d::candidate(&f,decl,"accent.fill",&[(vec![],["l".into(),"d".into()])],&|c|if c=="l"{a.is_some()}else{b.is_some()},&|c|if c=="l"{a}else{b}.map(str::to_owned),&|_,_|None);
        let mut out=vec![];
        if r.is_some(){word(&mut out,1);word(&mut out,1)}else{word(&mut out,0);word(&mut out,0)}
        record(17,&s,&[],&out)
    }
    for (a,b) in [("red","#ff0000"),("#1083fe","#1083fe"),("red","blue")]{
        let rows=[("accent","a",a),("accent","b",b)];
        let s=projection::groups(&f,&rows);
        let result=d::sample_group(&f,src,&rows);
        record(18,&s,&[],&result)
    }
}

fn mark_resolution(){
    use crate::{Op,Vocab,export_dials as d};
    let src="forma t\n\naxes\n  brand = x | y\n  dark-style = a | b  under scheme=dark\n\ndials\n  accent: color = #55abac\n\ntheme\n  first = accent\n  item = #fff\n    when brand=y: accent\n  other = #abccba\n";
    let vocab=Vocab::default();
    let mut f=crate::check(src,&vocab).unwrap();
    let modes=(0..f.tuples).map(|k|d::modes_of(&f,k)).collect::<Vec<_>>();
    let under=["dark-style"];
    // Exercise the role and first-match lookups against a folded table,
    // including a private duplicate declaration and a detached role name.
    for scenario in 0..4{
        if scenario==1{
            f.tokens[0].role=Some("AccentColor".into());
            f.tokens[0].name="surface".into();
        }
        if scenario==2{f.design.tokens[2].name.value="first".into()}
        if scenario==3{f.design.tokens[1].whens[0].conds[0].1="bad".into()}
        for (name,condition) in [("first",None),("ACCENTCOLOR",None),("SuRfAcE",None),("missing",None),("item",Some(("brand","bad"))),("item",Some(("brand","y"))),("item",Some(("brand","x"))),("item",Some(("dark-style","b"))),("item",Some(("absent","y")))]{
            let ops=[Op::SetToken{name:name.to_owned(),when:condition.into_iter().map(|(a,b)|(a.to_owned(),b.to_owned())).collect(),value:"red".into(),at:None,comment:None}];
            let raw=projection::marks(&f,&ops,&under,&modes);
            let pins=d::marks(&f,src,&ops,&mut [],&vocab,&under,&crate::export::branch);
            let mut out=vec![];
            for pin in pins{
                word(&mut out,2);word(&mut out,0);word(&mut out,pin.follows.len());
                for w in &pin.follows{field(&mut out,w.as_bytes())}
            }
            record(16,&raw,&[],&out)
        }
    }
}
