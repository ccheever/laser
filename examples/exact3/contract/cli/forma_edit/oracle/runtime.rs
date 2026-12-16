// MODULE ops
let v=serde_json::json!({"key":"k","files":{"a":"123"}});
out!(required(&v,"key"),optional(&v,"missing"),seen_files(&v,"files"),files_json(&[("b".into(),"".into(),"digest".into())]));
out!(parse_ops(&serde_json::json!([{"op":"remove-token","name":"x"}]),"d").map(|v|v.len()));
let mut f=contract_syntax::parse("component C\n  params\n    one: length = \"0\"\n  view\n    column\n").unwrap();
f.components[0].params.identity=Some("p.contract#C".to_owned());
let mut app=contract::forma_params::AppParams::default();
app.tokens=contract_lower::params::tokens(&f);
app.identities.push("p.contract#C".into());
app.library.push(("p.contract#C".into(),"C".into(),contract_lower::anatomy::Described{library:true,..Default::default()}));
let mut batch=parse_ops(&serde_json::json!([{"op":"set-param","name":"C.one","value":"8px"},{"op":"unset-param","name":"C.one"},{"op":"set-param","name":"unknown","value":"12px"}]),"d").unwrap();
let status=param_names(&mut batch,&[],&app);
out!(status,batch.iter().map(|(_,op)|match op{Op::SetParam{name,respell,..}|Op::UnsetParam{name,respell,..}=>(name,respell),_=>unreachable!()}).collect::<Vec<_>>());
let mut names=parse_ops(&serde_json::json!([
    {"op":"unset-param","name":"Gone.value"},
    {"op":"set-param","name":"C.one","value":"6px"},
    {"op":"unset-param","name":"C.one","file":"z"}
]),"d").unwrap();
let duplicate=vec![
    ("d".into(),"forma x\n\nparams\n  C.one = 3px\n".into(),String::new()),
    ("d".into(),"forma x\n\nparams\n  Gone.value = 1px\n  p.contract#C.one = 2px\n  C.one = 3px\n".into(),String::new()),
    ("d".into(),"not a design".into(),String::new()),
    ("z".into(),"forma x\n\nparams\n  C.one = 7px\n".into(),String::new())];
out!(param_names(&mut names,&duplicate,&app),names.iter().map(|(_,op)|match op{Op::SetParam{name,respell,..}|Op::UnsetParam{name,respell,..}=>(name,respell),_=>unreachable!()}).collect::<Vec<_>>());
for n in [4096,4097] {
    let mut limited=parse_ops(&serde_json::json!([
        {"op":"set-param","name":"C.one","value":"2px"},
        {"op":"set-param","name":"x".repeat(n),"value":"1px"}]),"d").unwrap();
    out!(param_names(&mut limited,&duplicate,&app),match &limited[0].1 {Op::SetParam{name,..}=>name.as_str(),_=>unreachable!()});
}
let token=app.tokens[0].token.clone();
out!(app.shown(&token),app.shown(&format!("x {token} {token}")),app.shown("param.not-known"));
app.tokens[0].identity="x.forma#C".to_owned();
out!(params(&app,"x.forma").list[0].from_design);
// MODULE param_lines
let p=line_of(&serde_json::json!({"component":"C","name":"one","kind":"length","default":"0"})).unwrap();
let t="component C\n  view\n    column\n";
out!(p,add(t,&p),remove(t,"C","one"));
let q=line_of(&serde_json::json!({"component":"C","name":"two","kind":"length","default":"0","attrs":{"priority":2,"range":"0..10","label":"Two","control":"slider"}})).unwrap();
out!(q,add(t,&q),remove(&add(t,&p).unwrap(),"C","one"));
out!(line_of(&serde_json::json!({"component":"C","name":"2","kind":"length","default":"0"})));
// MODULE contract
let a="style S\n  color=\"red\"\n";
let b="style S\n  color=\"blue\"\n";
let op=split(&json!([{"op":"set-state","style":"S","state":"hover","row":"opacity","value":0.5}])).unwrap().1.remove(0).1;
out!(string_literal("a\"b"),depth("a ( b ("),restore(b,&inverse(a,b)),file_diff("a",a,b));
out!(split(&json!([{"op":"remove-param","component":"C","name":"x"}])),state_edit(a,&op));
out!(file_of(None,&op,&[("f.contract".into(),a.into())]),files(vec![(None,op)],&[("f.contract".into(),a.into(),"hash".into())]));
out!(split(&json!([{"op":"add-param","component":"C","name":"two","kind":"length","default":"0","attrs":{"priority":2,"range":"0..10"}}])));
let last=std::cell::RefCell::new(vec!["dropped".into()]);
let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
out!(owned_kept(root,(vec!["src".into(),"Cargo.toml".into(),"absent".into()],true),&last));
out!(owned_kept(root,(vec!["z".into(),"z".into(),"Cargo.toml".into()],false),&last),last.borrow());
let mut planned=exact_forma::Planned{files:vec![],changed:vec![],class:exact_forma::Class::Live,
    diff:String::new(),synthetic:vec![],values:vec![]};
let files=vec![("x.contract".to_string(),b.into(),"digest".into()),("d.forma".into(),"".into(),"".into())];
let restore_ops=vec![("x.contract".to_string(),inverse(a,b)),("skip".into(),inverse(a,b))];
out!(plan(root,"d.forma",&files,&[],&restore_ops,true,&mut planned),planned);
let set=split(&json!([{"op":"set-state","style":"S","state":"hover","row":"opacity","value":0.5}])).unwrap().1.remove(0).1;
out!(plan(root,"d.forma",&files,&[("missing".into(),set.clone())],&[],true,&mut planned));
// Split the UTF-8 sequence across a fragment boundary and vary only the tail.
let prefix=format!("{}é","x".repeat(65535));
let huge=format!("{prefix}a.contract");
let other=format!("{prefix}b.contract");
let long_files=vec![(huge.clone(),b.into(),"digest".into())];
let mut long_plan=exact_forma::Planned{files:vec![],changed:vec![],class:exact_forma::Class::Live,
    diff:String::new(),synthetic:vec![],values:vec![]};
out!(plan(root,"d.forma",&long_files,&[(other,set.clone())],&[],true,&mut long_plan).is_err());
out!(plan(root,"d.forma",&long_files,&[],&[(huge,inverse(a,b))],true,&mut long_plan).is_ok(),long_plan.files.len(),contract::plan_digest(long_plan.diff.as_bytes()));
let raw=format!("{prefix}\0file");
out!(contract::plan_digest(file_diff(&raw,"a\0b","c\0d").as_bytes()));
let pos=split(&json!([{"op":"set-row","file":"x.contract","at":{"line":2,"col":3},"sha256":contract::plan_digest(b.as_bytes()),"row":"color","value":"green"}])).unwrap().1.remove(0).1;
out!(plan(root,"d.forma",&files,&[("x.contract".into(),set),("x.contract".into(),pos)],&[],true,&mut planned),planned);
let dir=std::env::temp_dir().join(format!("fe-probe-{}",std::process::id()));
std::fs::create_dir_all(&dir).unwrap();
let file=dir.join("app.contract");
std::fs::write(&file,"component App\n  view\n    column\n").unwrap();
out!(contract::compile_path_source_all(&file,"component Snapshot\n  view\n    column\n",false).is_ok(),contract::compile_path_source_all(&file,"style S\n",false).is_err());
out!(owned(&dir,&contract::source_graph(&file)));
let mut projected=contract::source_graph(&file);
let child=dir.canonicalize().unwrap().join("sub");
std::fs::create_dir_all(&child).unwrap();
projected.sources[0].path=child.join("child.contract");
for contents in [r#"{"name":"app"}"#,r#"{"name":1}"#,r#"{"name":""}"#,"{}","{"]{
    std::fs::write(child.join("package.json"),contents).unwrap();
    out!(owned(&dir,&projected));
}
std::fs::remove_dir_all(&child).unwrap();
let loaded=contract::forma_params::params_of(&file);
out!(loaded.failed,loaded.identities,loaded.library.len(),contract::forma_params::params_of(&dir.join("absent.contract")).failed);
let mut session=contract::CompileSession::new();
session.set_contract_overlay(file.clone(),"component Bad\n");
session.set_contract_overlay(file.clone(),"component App\n  view\n    column\n");
out!(session.contract_overlay(&file),session.compile_path_all(&file,false).is_ok());
let mut aliases=contract::CompileSession::new();
aliases.set_contract_overlay(dir.join("sub/./leaf.contract"),"first");
aliases.set_contract_overlay(dir.join("sub//leaf.contract"),"last");
out!(aliases.contract_overlay(&dir.join("sub/leaf.contract")),aliases.contract_overlay(&dir.join("leaf.contract")));
let bad=vec![("app.contract".to_string(),b.to_string(),"digest".to_string())];
let bad_ops=vec![("app.contract".to_string(),inverse(a,b))];
out!(plan(&dir,"d.forma",&bad,&[],&bad_ops,false,&mut planned));
let first=contract::retention_build(&file,None);
let second=contract::retention_build(&file,first.kept);
out!(second.reused,second.stale,second.kept.is_some(),second.paths.len());
std::fs::remove_dir_all(&dir).unwrap();
// MODULE history
let a="style S\n  :hover\n    opacity=0.3\n";
let b="style S\n  :hover\n    opacity=0.7\n";
let req=json!({"pairs":[{"file":"f.contract","before":a,"after":b}]});
let k=("S".into(),"hover".into(),"opacity".into());
out!(compare(&req),revert_plan(&req,&[("f.contract".into(),b.into(),"digest".into())]));
out!(overlap("border","border-left"),scan("x=( //"),commented("style S\n  :hover\n    opacity=0.3 // keep\n",&k,&[k.clone()]));
for (previous,next) in [
    ("style S\n  :hover\n    opacity=0\n","style S\n  :hover\n    opacity=-0\n"),
    (a,"style S\n  :hover\n    opacity=-\n      1\n"),
    (a,"// changed\nstyle S\n  :hover\n    opacity=0.3\n"),
    ("style S\n  :hover\n    border=\"a\"\n    border-left=\"b\"\n","style S\n  :hover\n    border-left=\"b\"\n    border=\"a\"\n"),
] {
    let pair=json!({"pairs":[{"file":"f.contract","before":previous,"after":next}]});
    out!(compare(&pair),revert_plan(&pair,&[("f.contract".into(),next.into(),"d".into())]));
}
let duplicated=format!("{a}\n{a}");
let pair=json!({"pairs":[{"file":"f.contract","before":duplicated,"after":b}]});
out!(compare(&pair),revert_plan(&req,&[("f.contract".into(),b.into(),"a".into()),("f.contract".into(),a.into(),"b".into())]));
let old="forma x\n\ntheme\n  a = 1px\n";
let new="forma x\n\ntheme\n  a = 2px\n";
let change=json!({"pairs":[{"file":"x.forma","before":old,"after":new}]});
out!(compare(&change),revert_plan(&change,&[("x.forma".into(),new.into(),"d".into())]));
// MODULE rows
let text="style S\n  color=\"red\"\n  opacity=0.5\n";
let parsed=contract_syntax::parse(text).unwrap();
let digest=contract::plan_digest(text.as_bytes());
let attrs=&parsed.styles[0].attrs;
let rows:Vec<_>=attrs.iter().enumerate().map(|(i,a)|AtRow{line:a.span.line,col:a.span.col,sha256:digest.clone(),
    row:a.name.clone(),state:None,value:if i==0{"\"blue\"".into()}else{"0.7".into()}}).collect();
out!(splice(text,&rows.iter().collect::<Vec<_>>()),splice(text,&[&rows[0],&rows[0]]),style_row(text,"S","color","\"blue\""));
out!(check(&attrs[0],"absent",None,&text.lines().map(str::to_owned).collect::<Vec<_>>()));
