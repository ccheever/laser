#[test]
fn design_scales() {
    use exact_forma::Kind;
    use crate::scale;
    let mut cx=crate::cx::LowerCx::default();
    for names in [vec![],vec!["space.md","accent","space.md"],vec!["radius.sm","é"]] {
        let names:Vec<_>=names.into_iter().map(str::to_owned).collect();
        scale::declare(&mut cx,names.clone());
        assert_eq!(cx.scale_declared,names);
        for word in ["space.md"," radius.sm ","unknown","space.xs"] {
            let read=scale::values(&cx,word);
            println!("DESIGN {}",serde_json::json!(["scale_names",names,word,read]));
        }
    }
    for (kind,tag,terms) in [
        (Kind::Length,1,vec!["calc(space.xs + 1px)","4px","4px"]),
        (Kind::Length,1,vec!["4px","calc(space.md * space.lg)","calc(space.xs + 1px)"]),
        (Kind::Length,1,vec!["2px","calc(space.md + 1px)","calc(space.xs + 1px)"]),
        (Kind::Length,1,vec!["calc(space.md + 1px)","calc(space.xs * space.lg)"]),
        (Kind::Length,1,vec![]),
        (Kind::Number,0,vec!["1","2","2","calc(space.xs + 1px)"]),
        (Kind::BoxShadow,2,vec!["0px space.xs 4px #000","none"]),
        (Kind::TextShadow,3,vec!["  0 space.md #000  "]),
        (Kind::TextShadow,3,vec!["0px 0px calc(space.md - 12px) red"]),
        (Kind::TextShadow,3,vec!["0 calc(space.md * space.lg) red"]),
        (Kind::BoxShadow,2,vec!["0 0 space.md #000","0 0 calc(space.md - 12px) red"]),
    ] {
        let values:Vec<_>=terms.into_iter().map(str::to_owned).collect();
        let expanded=scale::expanded(kind,&values);
        let refused=values.iter().find_map(|v|scale::refusal(kind,"gap",v));
        let locations:Vec<_>=expanded.iter().map(|v|scale::place(kind,&values,v)).collect();
        assert_eq!(scale::place(kind,&values,"absent"),None);
        println!("DESIGN {}",serde_json::json!(["scale_batch",tag,values,expanded,locations,refused]));
    }
}
