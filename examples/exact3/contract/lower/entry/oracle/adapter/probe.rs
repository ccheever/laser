#[cfg(test)]
#[test]
fn entry_adapter_probes() {
    let mut m=entry_memo::Memo::default();
    assert_eq!(m.read(1,"-0"),(3,1<<63));
    m.put(0,"-0",u64::MAX);
    assert_eq!(m.read(0,"-0"),(1,u64::MAX));
    assert_eq!(m.ty("-0"),None);
    assert_eq!(package_line(268435457),Some((0,1)));
    assert!(ComponentTier::Frames.compiles_defs());
    assert!(ComponentTier::Frames.compiles_frames());
    let mut c = cx::LowerCx::from_options(LowerOptions {
        stop:Some(StopMode::BeforeView),observe_icon_paths:true,..Default::default()
    });
    assert!(c.stops_before_view());
    c.icon_paths.as_mut().unwrap().push("file".into());
    c.candidates=[("old".to_owned(),false)].into_iter().collect();
    c.candidates.clear();
    c.candidates=[("x".to_owned(),true),("".to_owned(),false)].into_iter().collect();
    let captured=c.take_capture();
    assert_eq!(captured.icon_paths,vec![std::path::PathBuf::from("file")]);
    assert_eq!(captured.synthetic_candidates,vec![("x".to_owned(),true),("".to_owned(),false)]);
    assert!(c.take_capture().synthetic_candidates.is_empty());
    assert!(c.take_capture().icon_paths.is_empty());
    let f=contract_syntax::parse("component App\n  view\n    column\n      text \"hi\"\n").unwrap();
    let checked=contract_types::check_all(&f,true,tags::style,None).unwrap();
    let analysis=contract_analyze::check(&checked).unwrap();
    assert!(lower(&checked,&analysis,None).is_ok());
    let mut source=String::from("fn f0() -> number = 1\n");
    for i in 1..13 {
        source.push_str(&format!("fn f{i}() -> number = f{}() + 1\n",i-1));
    }
    let file=contract_syntax::parse(&source).unwrap();
    assert_eq!(keyframes::constant(&file.fns[12].body,&file.fns).as_deref(),Some("13"));
}
