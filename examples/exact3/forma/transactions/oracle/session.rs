fn native(d:&Design,r:&Retention){
    let mut retained=r.clone();
    let mut expected=vec![];
    for name in retained.retain_native_params(d){string(&mut expected,&name)}
    row(9,&txn::retention(d,r),&[],&expected)
}
fn retention_cases(){
    let mut d=parse("forma a\n\naxes\n  t = a | b\n\ntheme\n  root = AA + aA + bb\n    when t=b: .a-b_C 7.25% πσstar\n  aa = var(--custom, logo)\n  AA = other\n  bb = root\n\nicons\n  logo = friend\n  friend = logo\n").unwrap();
    for roots in [vec![],vec!["root"],vec!["ROOT","aa","FOO","logo"],vec!["missing"],vec!["friend","logo"]]{
        let mut r=Retention::default();r.words.insert("earlier".into());
        for w in roots{r.native_params.insert(w.into());}
        native(&d,&r);
    }
    for list in [None,Some(vec![]),Some(vec![d.tokens[0].name.clone()])]{
        d.exports=list;
        for flags in 0..8{
            let mut r=Retention{computed:flags&2!=0,computed_measure:flags&4!=0,bindable:flags&1!=0,..Default::default()};
            r.words.extend(["A","c","friend","x","z"].map(str::to_owned));
            for (name,role,kind) in [("root",None,Kind::Color),("ROOT",None,Kind::Number),("z",None,Kind::Length),
                ("missing",Some("x"),Kind::Length),("c",None,Kind::Color),("a",None,Kind::Length),("zz",None,Kind::Color)]{
                let mut p=vec![role.is_some() as u8,kind as u8];p.extend(name.as_bytes());
                row(10,&txn::retention(&d,&r),&p,&[r.keeps(&d,name,role,kind) as u8])
            }
        }
    }
    native(&Design::default(),&Retention{native_params:["".into(),"new".into()].into(),..Default::default()});
}
fn shape(f:&Folding,v:&Vocab,r:Option<&Retention>){
    let mut packed=r.cloned();
    if let Some(r)=&mut packed{r.retain_native_params(&f.design);}
    row(11,&txn::session(Some(f),packed.as_ref(),v,&[]),&[],session::shape(f,r,v).as_bytes())
}
fn delta(a:Option<&Folding>,b:Option<&Folding>,exprs:&[(String,bool)],app:bool){
    let names=session::changed_tokens(a,b);
    let moved=[a,b].into_iter().flatten().flat_map(|f|&f.tokens)
        .any(|t|names.contains(&t.name)&&matches!(t.kind,Kind::Duration|Kind::Easing));
    let mut out=vec![];u(&mut out,moved as u32);
    let expr=|x:&str|x.strip_prefix('~').and_then(|n|n.parse::<usize>().ok()).map(|i|exprs[i].0.clone());
    for name in &names{
        if let Some(x)=expr(name){
            u(&mut out,2);string(&mut out,&x);
            let index=b.and_then(|f|f.tokens.iter().position(|t|t.name==*name));
            u(&mut out,index.map_or(0,|i|i as u32+1));
            let indices=index.map_or(vec![],|i|b.unwrap().tokens[i].values.iter().enumerate().filter_map(|(j,v)|v.color().map(|_|j)).collect());
            u(&mut out,indices.len() as u32);for i in indices{u(&mut out,i as u32)}
        }else{u(&mut out,1);string(&mut out,name)}
    }
    if app{
        for f in b{
            for (t,decl) in f.tokens.iter().zip(&f.design.tokens){
                if names.contains(&t.name){
                    u(&mut out,3);string(&mut out,&expr(&t.name).unwrap_or_else(||decl.name.value.clone()));
                    strings(&mut out,&t.values.iter().map(Value::css).collect::<Vec<_>>())
                }
            }
        }
    }
    let pack=|f:Option<&Folding>|txn::session(f,None,&Vocab::default(),exprs);
    row(if app{14}else{13},&pack(a),&pack(b),&out)
}
fn session_cases(){
    retention_cases();
    let v=Vocab{roles:vec![Role{name:"Accent".into(),system:false,accent:true,fallback:["a".into(),"b".into()]},
        Role{name:"CanvasText".into(),system:true,accent:true,fallback:["x".into(),"y".into()]},
        Role{name:"other".into(),system:false,accent:false,fallback:["x".into(),"y".into()]}],..Default::default()};
    let mut f=check("forma t\n\naxes\n  a = left | right\n\ntheme\n  bg = #fff\n  ink = #000  pair=bg\n    when a=right: #f3f3f3\n  type.fixed = 14px/1.4 serif\n",&Vocab::default()).unwrap();
    f.icons.push(Icon{name:"app".into(),sf:Some("star".into()),material:None,svg:Some("a\\b.svg".into()),line:1,written:2,col:3});
    f.design.dials=parse("forma t\n\ndials\n  x: length = 5px\n").unwrap().dials;
    f.design.axes[0].under_dark=true;
    let mut g=f.clone();
    g.tokens[0].role=Some("Accent".into());g.tokens[0].fixed=true;
    g.tokens[0].values=["-ExaCT-accent","CANVAStEXT","-exact-other","var(--x)"].map(|x|Value::Color(Folded::Host(Host::Role(x.into())))).to_vec();
    g.tokens[1].kind=Kind::Family;g.tokens[1].values=vec![Value::Family("serif, \"x\"".into())];
    let mut r=Retention::default();
    r.words.insert("type.fixed".into());
    for f in [&f,&g]{
        shape(f,&v,None);shape(f,&v,Some(&r));
        let mut all=r.clone();all.bindable=true;all.folded=["ink".into(),"-exact-ACCENT".into(),"hidden".into()].into();
        shape(f,&v,Some(&all))
    }
    let mut h=g.clone();h.tokens[2].name="~0".into();h.design.tokens[2].name.value="~0".into();
    h.tokens[0].kind=Kind::Easing;h.tokens[1].kind=Kind::Duration;h.tokens[2].values=g.tokens[0].values.clone();
    h.tokens[2].values.push(Value::Number(3.));shape(&h,&v,Some(&Retention::default()));
    let x=[("expr".to_owned(),true)];
    for (a,b) in [(None,None),(Some(&h),None),(None,Some(&h)),(Some(&f),Some(&f)),(Some(&g),Some(&h)),(Some(&h),Some(&g)),(Some(&f),Some(&h))]{
        for app in [true,false]{delta(a,b,&x,app)}
    }
    let mut k=f.clone();k.tokens[0].values=vec![Value::Number(0.)];
    let mut changed=k.clone();
    changed.tokens[0].values=vec![Value::Length(Length::Px(0.))];
    changed.design.tokens[0].name.value="BG".into();
    delta(Some(&k),Some(&changed),&[],true);
    for n in [-0.,1.,-1.,f64::NAN]{
        let mut b=k.clone();b.tokens[0].values=vec![Value::Number(n)];
        delta(Some(&k),Some(&b),&[],true)
    }
    for source in ["a","color(-","color(--","Color(--x)","aCOLOR(--","Xcolor(-x","COLoR(-😀","πColor(--変)"]{
        let mut d=f.design.clone();d.tokens[1].whens[0].value.value=source.into();
        let flag=source.to_ascii_lowercase().contains("color(--");
        row(12,&txn::retention(&d,&Retention::default()),&[],&[flag as u8]);
        d.tokens[0].value.value=source.into();d.tokens[1].whens.clear();
        row(12,&txn::retention(&d,&Retention::default()),&[],&[flag as u8])
    }
    row(12,&[],&[],&[1]);
    plan_cases()
}

fn plan_cases(){
    let original="forma t\n\ntheme\n  ink = #fff\n";
    let files=["app","misc","other"].map(|p|(p.into(),original.into()));
    let op=||Op::SetToken{name:"ink".into(),value:"#777".into(),when:vec![],at:None,comment:None};
    for keys in [vec!["other","app","app"],vec!["app","unknown","bad"],vec![],vec!["other","misc"]]{
        let ops=keys.iter().map(|p|(p.to_string(),op())).collect::<Vec<_>>();
        let s=txn::paths(&files,&ops,"app");
        for (i,(name,_)) in files.iter().enumerate(){
            for undo in [false,true]{
                let mut out=vec![];
                let mine=keys.iter().enumerate().filter(|(_,p)|**p==name).map(|(i,_)|i).collect::<Vec<_>>();
                u(&mut out,if mine.is_empty(){0}else{match (i,undo){(0,true)=>7,(0,false)=>6,(_,true)=>3,_=>1}});
                for j in mine{u(&mut out,j as u32)}
                row(if undo{18}else{17},&s,&[i as u8],&out)
            }
        }
        let mut out=vec![];
        if keys.contains(&"unknown"){
            let error=plan(&files,&ops,&Vocab::default(),false,Synthetic::default()).unwrap_err();
            assert_eq!(error[0].0,"unknown");
            string(&mut out,&error[0].0);out.extend(error[0].1.message.as_bytes())
        }
        row(19,&s,&[],&out)
    }
    for (i,class) in [Class::Live,Class::Rebuild].iter().enumerate(){row(21,&[i as u8],&[],class.name().as_bytes())}
    for bit in 0u8..128{row(20,&[bit],&[],&[(bit!=0) as u8])}
    for (a,b) in [("",""),("a","a"),("a","b"),("ab","a"),("","a")]{row(23,a.as_bytes(),b.as_bytes(),&[(a!=b) as u8])}
    for mut pairs in [vec![],vec![("a","b")],vec![("z","b"),("a","c"),("a","c"),("a","b"),("a","b"),("a","a"),("á","x"),("ab","")]]{
        let mut b=vec![];
        for (p,n) in &pairs{string(&mut b,p);string(&mut b,n)}
        pairs.sort();pairs.dedup();
        let mut sorted=vec![];
        for (p,n) in pairs{string(&mut sorted,p);string(&mut sorted,n)}
        row(22,&b,&[],&sorted)
    }
    let base=1<<30;
    let x=[("ink".to_string(),true),("bad".into(),false),("also-bad".into(),false)];
    for (initial,lines) in [(true,vec![]),(false,vec![base+1]),(false,vec![base+2,base+1,base+2]),(false,vec![base]),
        (false,vec![base-1]),(false,vec![base+3]),(false,vec![]),(false,vec![base+1,1])]{
        let ok=initial||!lines.is_empty()&&lines.iter().all(|&n|n>base&&n<base+3);
        let mut out=vec![];u(&mut out,ok as u32);
        if ok{for (i,(name,_)) in x.iter().enumerate(){
            let line=base+i as u32;
            if !lines.contains(&line){u(&mut out,line);string(&mut out,&format!("~{i}"));string(&mut out,name)}
        }}
        row(if initial{15}else{16},&txn::synthetic(&x,&lines),&[],&out)
    }
}
