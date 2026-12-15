mod dt_directory;
use std::path::{Path,PathBuf};
use std::os::unix::ffi::OsStrExt;
static SKIP:std::sync::OnceLock<usize>=std::sync::OnceLock::new();
mod original;
mod adapted;
#[allow(unused_imports)] mod bindings {include!("abi/corpus.rs");}
use bindings::ffi as dt_ffi;

mod script {
    #[derive(Debug,Clone,PartialEq)]
    pub enum Event{Tap(String),InputLand,Clock(f64)}
    #[derive(Debug,Clone,PartialEq)]
    pub enum Expect{State(String,u8,Vec<String>),Text(String,String),Tree(String,bool)}
    #[derive(Debug,Clone,PartialEq)]
    pub enum Item{Event(Event),Expect(Expect,u8),Observe(u8),Settle{},Until{}}
    #[derive(Debug,Clone,PartialEq,Default)]
    pub struct Case{
        pub name:String,pub source:String,pub path:Option<std::path::PathBuf>,pub seed:Option<u64>,
        pub events:Vec<Event>,pub stored:bool,pub prerendered:bool,pub launch:(),
    }
    #[derive(Debug,Clone,PartialEq)]
    pub struct Scripted{pub case:Case,pub items:Vec<Item>,pub delivery:usize}
    pub fn scripted(name:&str,src:&str,path:Option<&std::path::Path>)->Result<Vec<Scripted>,String>{
        if src.contains("script_error"){return Err(format!("script {name}"))}
        if src.contains("script_ok"){return Ok(vec![super::fixture(name,src,path)])}
        Ok(vec![])
    }
    pub fn state_holds(value:Option<&str>,_:u8,xs:&[String])->bool{value.is_some_and(|v|xs.iter().any(|x|x==v))}
}
use script::{Item,Case,Scripted,Expect,Event};
fn fixture(name:&str,src:&str,path:Option<&Path>)->Scripted{
    Scripted{case:Case{name:name.into(),source:src.into(),path:path.map(Path::to_path_buf),..Case::default()},
             items:vec![Item::Observe(1)],delivery:7}
}
mod leanrun{pub fn project()->std::path::PathBuf{".".into()}}
mod property_corpus{
    use super::*;
    pub fn cases(path:&Path,name:&str,src:&str)->Result<Option<Vec<Scripted>>,String>{
        if src.contains("property_error"){return Err(format!("property {name}"))}
        if src.contains("property_empty"){return Ok(Some(vec![]))}
        if src.contains("property_ok"){return Ok(Some(vec![fixture(name,src,Some(path))]))}
        Ok(None)
    }
}
mod exact_plan {
    pub struct Slot{pub persist:bool}
    pub struct Plan {pub slots:Vec<Slot>,pub lines:Vec<String>}
}
fn compile(c:&Case)->Result<exact_plan::Plan,String>{
    if c.source.starts_with("error"){return Err("compile".into())}
    Ok(exact_plan::Plan{slots:c.source.bytes().take(6).map(|b|exact_plan::Slot{persist:b==112}).collect(),
                        lines:c.source.split('\n').map(str::to_string).collect()})
}
mod oracle{
    use super::*;
    pub struct Oracle;
    impl Oracle {pub fn new(_:&exact_plan::Plan,_:u64)->Self{Self}}
}
mod observe{
    use super::*;
    pub fn run(p:exact_plan::Plan,_:oracle::Oracle,_:&[Event])->(Vec<String>,()){(p.lines,())}
    pub fn quote(s:&str)->String{format!("{s:?}")}
}
mod state_path {
    use super::*;
    pub fn value<'a>(_:&exact_plan::Plan,lines:&'a[String],_:&str)->Option<&'a str>{
        lines.iter().find_map(|s|s.strip_prefix("slot n "))
    }
}
mod settle{
    pub fn expand(s:&mut super::Scripted,_:Option<()>)->Result<(),String>{s.delivery+=1;Ok(())}
}
fn hex(s:&str)->String{s.as_bytes().iter().map(|b|format!("{b:02x}")).collect()}
fn pack(items:&[String])->String {
    let mut out="v".to_string();
    for s in items {out.push(':');out+=&hex(s);}
    out
}
fn random(seed:&mut u64,n:usize)->usize {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed>>32) as usize % n
}
fn files(){
    std::fs::create_dir_all("dir/sub").unwrap();
    let names=["dir/a.contract","dir/a.test.contract","dir/.contract","dir/other","dir/sub/b.contract",
               "dir/sub/.test.contract","dir/sub/é.test.contract","dir/sub/a..contract"];
    for name in names {std::fs::write(name,b"").unwrap()}
    for name in names.into_iter().chain(["dir","dir/sub","dir/missing"]) {
        let path=Path::new(name);
        let mut a=vec![]; let mut b=vec![];
        let r=original::collect(path,&mut a);let s=adapted::collect(path,&mut b);
        assert_eq!((r,&a),(s,&b));
        if path.is_file() {
            let child=path.extension().is_some_and(|x|x=="contract")&&!a.is_empty();
            println!("F\t{}\t{}\t{}",hex(name),!a.is_empty() as u8,child as u8);
        }
    }
}
fn workflows(){
    let sources=["p script_ok \"tabpanel\"","p property_ok script_error","property_empty script_error",
                 "property_error script_ok","script_error","view \"a\" 0","error"];
    std::fs::create_dir_all("cases/a").unwrap();
    for (i,data) in sources.iter().enumerate(){
        let path=if i==0{"cases/a/sub.contract".into()}else{format!("cases/a{i}.contract")};
        std::fs::write(&path,data).unwrap();
    }
    std::fs::write("bad",&[0xff]).unwrap();
    for dirs in [vec![],vec!["cases"],vec!["cases","cases//./a","./cases/a3.contract","cases/a"],
                 vec!["cases","bad"],vec!["does-not-exist"],vec!["cases/a4.contract"]] {
        let inputs=dirs.iter().map(PathBuf::from).collect::<Vec<_>>();
        let expected=original::corpus(&inputs);
        assert_eq!(expected,adapted::corpus(&inputs),"{dirs:?}");
    }
}
fn order(i:usize){
    let words=["","/","./",".","..","a/b","a./","..a","ab","a//./b","a/..","a.b","a","b","é","a./b",
               "./a","//./a","a/b/","../a/./..","a/b/c","...","/..","a/./b"];
    let mut seed=i as u64;
    let paths=(0..i%8).map(|_|PathBuf::from(words[random(&mut seed,words.len())])).collect::<Vec<_>>();
    let mut expected=(0..paths.len() as u32).collect::<Vec<_>>();
    expected.sort_by(|&a,&b|paths[a as usize].cmp(&paths[b as usize]));
    assert_eq!(expected,adapted::dt_sorted_files(&paths),"{paths:?}");
}
fn run(source:&str,i:usize,emit:bool){
    let name="α.example";
    let x=original::explore(name,source,None);
    let y=adapted::explore(name,source,None);
    assert_eq!(x,y);
    let mut s=x;
    s.case.seed=(i%2==0).then_some(i as u64);
    s.case.prerendered=i%5==1;
    s.items.push(Item::Observe(3));
    let stored=original::stored_variants(vec![s.clone()]);
    assert_eq!(stored,adapted::stored_variants(vec![s.clone()]));
    assert_eq!(original::prerendered_variants(stored.clone()),adapted::prerendered_variants(stored.clone()));
    let lines=source.split('\n').map(str::to_string).collect::<Vec<_>>();
    let mut steps=vec!["== boot".to_string()];
    steps.extend(lines.clone());
    let p=exact_plan::Plan{slots:vec![],lines:vec![]};
    let text=Expect::Text("x".into(),"a".into());
    let state=Expect::State("n".into(),0,vec!["yes".into()]);
    let tree=Expect::Tree("x".into(),i%2==0);
    let first=match i%5 {0=>text,1=>tree,2=>state,_=>Expect::Tree("α".into(),false)};
    s.items=vec![Item::Observe(1),Item::Expect(first,0),Item::Event(Event::InputLand),
                 Item::Expect(Expect::Tree("x".into(),i%3==0),0)];
    if i%7==0 {s.items.insert(0,Item::Settle{});}
    if i%7==1 {s.items.insert(1,Item::Until{});}
    assert_eq!(original::expectations_on(&s,&p,&steps),adapted::expectations_on(&s,&p,&steps));
    let path=Path::new(source);
    let expected=path.extension().is_some_and(|x|x=="contract")&&!source.ends_with(".test.contract");
    if !source.ends_with('/')&&!source.ends_with("/.") {
        assert_eq!(dt_ffi::dt_collect(path.as_os_str().as_bytes(),false,true,false).unwrap(),expected as u32);
    }
    if emit {
        let ids=s.case.events.iter().filter_map(|e|if let Event::Tap(id)=e{Some(id.clone())}else{None}).collect::<Vec<_>>();
        let mut views=vec![];
        for e in [Expect::Text("x".into(),"a".into()),Expect::Tree("x".into(),true),Expect::Tree("x".into(),false)] {
            s.items=vec![Item::Expect(e,0)];
            views.push(original::expectations_on(&s,&p,&steps).is_ok() as u8);
        }
        let plan=compile(&s.case);
        let persists=plan.as_ref().map(|p|p.slots.iter().map(|s|s.persist as u8).collect::<Vec<_>>()).unwrap_or_default();
        let panels=original::prerendered_variants(vec![s.clone()]).len()==2;
        println!("S\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",pack(&lines),plan.is_ok() as u8,pack(&ids),hex(source),
            packbytes(&persists),(stored.len()==2) as u8,s.case.prerendered as u8,panels as u8,packbytes(&views));
    }
}
fn packbytes(xs:&[u8])->String{xs.iter().map(|b|format!("{b:02x}")).collect()}
fn main(){
    let rounds=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    if let Some(i)=std::env::args().nth(2) {SKIP.set(i.parse().unwrap()).unwrap();}
    files();
    workflows();
    let words=["","view \"x\" \"a\"","view \"x\" \"aa\"","view \"x\" \"a\"!","view \"x\" ","view \"xx\" \"a\"",
               "view \"\" hello","view \"ab\\c\" a","view \"broken","view \"α\" yes","view \"a\" b\" c",
               "== tap","slot n yes","slot n no","p","\"tabpanel\"","tabpanel","error","x.contract","foo.test.contract"];
    let mut seed=42;
    for (i,s) in words.iter().enumerate(){run(s,i,true)}
    for i in 0..rounds {
        order(i);
        let mut s=String::new();
        for j in 0..i%6 {
            if j>0{s.push('\n')}
            s.push_str(words[random(&mut seed,words.len())]);
        }
        run(&s,i,i<34)
    }
}
