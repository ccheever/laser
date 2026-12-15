// Public endpoints plus direct calls from inside the example to the
// private helpers. Every line must agree before any binding is skipped.
fn main(){
    use import::{Mapped,Unmapped,engine as e,kinds as k,landing as l};
    let d=parse("forma t\n\ntheme\n  a: length = 1px\n  label = a\n  b: number = missing\n").unwrap();
    let v=Vocab::default();
    let css="/* hide */:root{--a: #123;--b:var(--a)}";
    let (blocks,deep)=import::css_read(css);
    println!("{:?} {:?} {:?} {:?}",import::strip_comments(css),blocks,deep,import::source_read(&blocks,&deep));
    println!("{:?} {:?} {:?}",import::forma_name("tw",&["1-x","Y"]),import::squash(" a  b "),import::counted(1,2,0));
    println!("{:?}",import::source_bound([("a","x".repeat(4097).as_str())]));
    println!("{:?} {:?}",import::unfolded("4xy"),import::colour_literal("#123"));
    let doc=import::dtcg_doc(r#"{"x":[true,"b",{"y":"a"}]}"#,&|_|unreachable!()).unwrap();
    let mut strings=vec![];import::json_strings(&doc,&mut strings);
    println!("{doc:?} {strings:?}");
    let side=(None,false);
    let decls:Vec<e::Decl>=vec![
        ("root".into(),"--b".into(),"var(--a)".into(),vec![side.clone()]),
        ("root".into(),"--a".into(),"#123".into(),vec![side.clone()]),
        ("dark".into(),"--a".into(),"bad".into(),vec![(None,true)]),
        ("root".into(),"--b".into(),"#000".into(),vec![side.clone()]),
    ];
    let names=e::name(&decls,|x|Some(x[2..].to_string()));
    let literal=|s:&str|s.starts_with('#').then(||s.to_owned());
    println!("{:?} {:?} {:?}",names,e::assemble(&decls,&names,&[],&literal),e::guard(&decls,&names,&literal));
    println!("{:?} {:?} {:?} {:?}",e::reference(" var(--a) "),e::block_name(&(Some("a".into()),true)),e::split_compound("a.b[x]"),e::nested(&[&"a,b".into(),&"& .x".into()]));
    println!("{:?} {:?} {:?} {:?}",k::written("number"),k::bare("var(--a)",|_|Some("a".into())),k::vars_in("var(--x)"),k::folded("length","2px"));
    let t=|n:&str,kind:Option<&'static str>,s:&str|Mapped{name:n.into(),kind,value:s.into(),whens:vec![]};
    let mut a=t("a",Some("length"),"2px");
    a.whens.push((vec![("app".into(),"other".into())],"4px".into()));
    let axes=vec![("app".into(),vec!["one".into(),"other".into()])];
    let ts=vec![a.clone(),t("broken",Some("length"),"12%"),t("wrong name",Some("number"),"1")];
    println!("{:?}",import::reconcile(&d,&axes,&["app"],&ts));
    println!("{:?}",k::unfolded(&ts,&axes,&d,&v));
    println!("{:?}",k::refused(&ts,(&axes,&["app"]),&d,&v));
    let empty=parse("forma app\n").unwrap();
    let incoming=[t("p",Some("number"),"12"),t("alias",Some("number"),"p")];
    println!("{:?}",k::refused(&incoming,(&[],&[]),&empty,&v));
    println!("{:?}",l::landing(&incoming,&[("bad key".into(),vec!["x".into()])],&[],&empty,&v));
    let d=parse("forma t\n\ndials\n  dial: color = #ffffff\n\ntheme\n  ink = dial\n  label = ink\n    when scheme=dark: #000000\n").unwrap();
    let full=parse("forma app\n\naxes\n  theme = default | blue\n\ntheme\n  size: length = 1rem\n    when theme=default: 4px\n    when theme=blue: 8px\n  derived: length = calc(size + 1px)\n").unwrap();
    let extend=[("theme".into(),vec!["red".into()])];
    println!("{:?}",l::landing(&incoming,&extend,&["theme"],&full,&v));
    let invalid=[t("café",None,"#ffffff"),t("has spaces",None,"red"),t("x",None,"#ffff00 # comment")];
    println!("{:?}",k::refused(&invalid,(&[],&[]),&empty,&v));
    println!("{:?}",l::landing(&invalid,&[],&[],&empty,&v));
    let replace=[t("ink",None,"#000000")];
    println!("{:?}",k::refused(&replace,(&[],&[]),&d,&v));
    let roles=vec![("label".into(),false)];
    let mut ts=vec![t("ink",None,"#112233"),t("a",None,"ink"),t("c",None,"a")];
    let reached=import::reach::names_reaching(&d,&roles,&ts,&|m,_|m.is_some_and(|t|t.name=="ink"));
    println!("{:?} {:?} {:?}",reached.contains("label"),import::split_roles(&d,&roles,&ts,&[]),import::orphaned_dial(&d,&d.tokens[0]));
    let sources=vec![("ink".into(),vec![Unmapped{block:"root".into(),name:"--ink".into(),value:"red".into(),why:"".into(),token:None}])];
    let mut unmapped=vec![];
    let settled=budget::measured(100000,||l::settle(&mut ts,&sources,(&[],&[]),&d,&v,&mut unmapped));
    println!("{settled:?} {ts:?} {unmapped:?}");
    let d=parse("forma t\n\ntheme\n  a = 1px\n  b: number = missing\n").unwrap();
    println!("{:?}",l::landing(&[t("a",None,"#123456")],&[],&[],&d,&v))
}
