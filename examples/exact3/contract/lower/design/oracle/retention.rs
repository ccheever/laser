#[test]
fn design_retention_vectors() {
    use crate::{DeclaredView, StopMode};
    use contract_syntax::Span;
    let file = contract_syntax::parse("component App\n  view\n    text \"hello\"\n").unwrap();
    let root = &file.components[0];
    let design = exact_forma::Design::default();
    let blank = || rows::Typing::new(Default::default(), Default::default());
    for keep in [false, true] {
        for offer in 0..5 {
            for stop in [
                None,
                Some(StopMode::FirstRefusal),
                Some(StopMode::BeforeView),
                Some(StopMode::RetentionOnly),
            ] {
                let mut cx = LowerCx::default();
                cx.keep_design_scan = true;
                let fresh = Arc::new(rows::Declared::default());
                let previous = Arc::new(if offer == 2 {
                    rows::Declared::new(Default::default(), vec![("a".into(), "b".into(), 1, None)])
                } else {
                    rows::Declared::default()
                });
                if offer != 0 {
                    scan(
                        &mut cx,
                        &file,
                        root,
                        &design,
                        &previous,
                        blank,
                        &HashSet::new(),
                        &[],
                    );
                }
                if offer == 3 {
                    cx.declared_views
                        .insert("a".into(), DeclaredView::default());
                }
                let carried = [Attr {
                    name: "color".into(),
                    value: contract_syntax::Expr::Str("ink".into(), Span::default()),
                    span: Span::default(),
                    written: true,
                }];
                cx.keep_design_scan = keep;
                cx.stop = stop;
                cx.left.words.insert("sentinel".into());
                let mut calls = 0;
                scan(
                    &mut cx,
                    &file,
                    root,
                    &design,
                    &fresh,
                    || {
                        calls += 1;
                        blank()
                    },
                    &HashSet::new(),
                    if offer == 4 { &carried } else { &[] },
                );
                let stored = cx.design_scan.as_ref().map_or(0, |s| {
                    if Arc::ptr_eq(&s.declared, &previous) {
                        1
                    } else {
                        2
                    }
                });
                println!(
                    "DESIGN {}",
                    serde_json::json!([
                        "retain",
                        keep,
                        offer,
                        cx.stops_at_refusal(),
                        calls,
                        stored,
                        !cx.left.words.contains("sentinel")
                    ])
                );
            }
        }
    }
}

#[test]
fn design_carried() {
    use contract_syntax::{Expr, Span};
    let file = contract_syntax::parse("component App\n  view\n    text \"hello\"\n").unwrap();
    let root = &file.components[0];
    let d = exact_forma::Design::default();
    let blank = || rows::Typing::new(Default::default(), Default::default());
    let attr = Attr {
        name: "color".into(),
        value: Expr::Str("ink".into(), Span::default()),
        span: Span::point(3, 1),
        written: true,
    };
    for change in 0..6 {
        let mut cx = LowerCx::default();
        cx.keep_design_scan = true;
        let original = Arc::new(rows::Declared::default());
        let current = Arc::new(rows::Declared::default());
        let mut attrs = vec![attr.clone()];
        scan(
            &mut cx,
            &file,
            root,
            &d,
            &original,
            blank,
            &HashSet::new(),
            &attrs,
        );
        match change {
            1 => attrs[0].name = "other".into(),
            2 => attrs[0].span = Span::point(3, 2),
            3 => attrs[0].written = false,
            4 => attrs[0].value = Expr::Str("paper".into(), Span::default()),
            5 => attrs.clear(),
            _ => {}
        }
        scan(
            &mut cx,
            &file,
            root,
            &d,
            &current,
            blank,
            &HashSet::new(),
            &attrs,
        );
        let reused = Arc::ptr_eq(&cx.design_scan.unwrap().declared, &original);
        println!("DESIGN {}", serde_json::json!(["carry", change, reused]));
    }
}

#[test]
fn design_retained_defaults() {
    use serde_json::json;
    let file = contract_syntax::parse("component App\n  view\n    text \"hello\"\n").unwrap();
    let blank = || rows::Typing::new(Default::default(), Default::default());
    let design = exact_forma::Design::default();
    for (a,b) in [
        (json!(-0.0),json!(0.0)),
        (json!(1),json!(1.0)),
        (json!(false),json!(0)),
        (json!([true,null]),json!([null,true])),
        (json!({"a":-1,"b":["é",2]}),json!({"b":["é",2],"a":-1})),
        (json!({"k":[-1,2]}),json!({"k":[-1,3]})),
        (json!(u64::MAX),json!(-1)),
    ] {
        let mut cx = LowerCx::default();
        cx.keep_design_scan = true;
        let prior = Arc::new(rows::Declared::default());
        let current = Arc::new(rows::Declared::default());
        let same = a == b;
        for (declared, value) in [(&prior,a),(&current,b)] {
            cx.declared_views.entry("view".into()).or_default().defaults.insert("prop".into(),value);
            scan(&mut cx,&file,&file.components[0],&design,declared,blank,&HashSet::new(),&[]);
        }
        assert_eq!(Arc::ptr_eq(&cx.design_scan.unwrap().declared,&prior),same);
    }
}

#[test]
fn design_declaration_identity() {
    use std::time::{Duration,UNIX_EPOCH};
    let file=contract_syntax::parse("component App\n  view\n    text \"hello\"\n").unwrap();
    let design=exact_forma::Design::default();
    let blank=||rows::Typing::new(Default::default(),Default::default());
    let font=|id,faces|crate::DeclaredFont{stack:exact_plan::StacksId(id),faces};
    let make=|change| {
        let mut fonts=std::collections::BTreeMap::new();
        fonts.insert("Atlas".to_owned(),font(9,vec![(400,false),(700,true)]));
        fonts.insert("atlas".to_owned(),font(10,vec![]));
        fonts.insert("Écho".to_owned(),font(11,vec![(u16::MAX,false)]));
        let time=UNIX_EPOCH+Duration::new(19,123);
        let mut files:Vec<rows::FontFile>=vec![
            ("a/font".into(),"/real/file".into(),u64::MAX,Some(time)),
            ("b".into(),"c".into(),7,None)
        ];
        match change {
            1=>{fonts.get_mut("atlas").unwrap().stack=exact_plan::StacksId(0);}
            2=>fonts.get_mut("Atlas").unwrap().faces[1].0=699,
            3=>fonts.get_mut("Atlas").unwrap().faces[0].1=true,
            4=>fonts.get_mut("Atlas").unwrap().faces.reverse(),
            5=>{fonts.remove("atlas");}
            6=>{let v=fonts.remove("Atlas").unwrap();fonts.insert("ATLAS".into(),v);}
            7=>files[0].0="a//./font/".into(),
            8=>files[0].1="/real/other".into(),
            9=>files[0].2-=1,
            10=>files[0].3=Some(time+Duration::from_nanos(1)),
            11=>files[0].3=None,
            12=>files.reverse(),
            13=>files[0].3=Some(UNIX_EPOCH-Duration::new(19,123)),
            14=>fonts.get_mut("atlas").unwrap().faces.push((0,false)),
            15=>files[1].0="other".into(),
            16=>{fonts.clear();files.clear();}
            _=>{}
        }
        Arc::new(rows::Declared::new(fonts,files))
    };
    for i in 0..=17 {
        let old=make(if i==17 {16}else{0});
        let live=make(if i==17 {16}else{i});
        let mut cx=LowerCx::default();
        cx.keep_design_scan=true;
        for decl in [&old,&live] {
            scan(&mut cx,&file,&file.components[0],&design,decl,blank,&HashSet::new(),&[]);
        }
        let reused=Arc::ptr_eq(&cx.design_scan.unwrap().declared,&old);
        assert_eq!(reused,old==live);
        let (n,names,records,faces,past,current)=rows::design_declarations(&old,&live);
        println!("DESIGN {}",serde_json::json!(["declared",n,names,records,faces,past,current,reused]));
    }
}
