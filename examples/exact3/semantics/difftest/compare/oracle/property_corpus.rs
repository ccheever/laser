// Feed the original workflow real files, holding responses at the
// external contract, property and script APIs fixed for the pair.
extern crate self as contract;
use std::cell::RefCell;
use std::path::Path;
use std::os::unix::ffi::OsStrExt;
static SKIP:std::sync::OnceLock<usize>=std::sync::OnceLock::new();
thread_local! {
    static OUTPUT:RefCell<Vec<String>>=RefCell::default();
    static READS:RefCell<Vec<String>>=RefCell::default();
}
macro_rules! println {
    ($($arg:tt)*) => {crate::OUTPUT.with_borrow_mut(|out|out.push(format!($($arg)*)))};
}
fn drain()->Vec<String>{OUTPUT.with_borrow_mut(std::mem::take)}
mod original;
mod adapted;
#[allow(unused_imports)] mod bindings {include!("abi/property_corpus.rs");}
use bindings::ffi as dt_ffi;

#[derive(Debug)]
struct Error {message:String}
impl std::fmt::Display for Error {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"read error {}",self.message)}
}
struct Decl {name:String}
fn properties(text:&str)->Result<Vec<Decl>,String>{
    if text=="bad properties" {return Err(text.into())}
    Ok(text.split('|').map(|s|Decl{name:s.into()}).collect())
}
fn check_properties_path(_:&Path,_:&[Decl])->Result<(),Vec<Error>> {
    READS.with_borrow(|messages|if messages.is_empty(){Ok(())}
      else {Err(messages.iter().map(|message|Error{message:message.clone()}).collect())})
}
fn tests(text:&str)->Result<Vec<usize>,String>{
    if text=="bad tests" {return Err(text.into())}
    Ok(if text=="bad script" {vec![0,999]} else {(0..text.matches('|').count()).collect()})
}
mod script {
    use super::*;
    pub struct Case {pub path:Option<std::path::PathBuf>,pub name:String,pub source:String}
    #[derive(Debug,PartialEq)]
    pub struct Scripted(pub usize);
    pub fn test_case(_:&str,_:&str,_:Option<&Path>,t:&usize,_:Option<()>)->Result<Scripted,String>{
        if *t==999 {Err("invalid script".into())} else {Ok(Scripted(*t))}
    }
}
fn explore(_:&str,_:&str,_:Option<&Path>)->script::Scripted{script::Scripted(100)}
mod property {
    use super::*;
    pub struct Failure {pub step:usize,pub observed:String,pub property:usize}
    pub struct Report {pub failures:Vec<Failure>}
    pub fn evaluate(decls:&[Decl],lines:&[String])->Report {
        Report{failures:lines.iter().enumerate().map(|(i,name)|Failure{
            step:i+1,observed:format!("value{i}"),property:decls.iter().position(|p|&p.name==name).unwrap()
        }).collect()}
    }
}
fn hex(s:&[u8])->String{s.iter().map(|v|format!("{v:02x}")).collect()}
fn pack(items:&[String])->String {
    let mut out="v".to_string();
    for s in items {out.push(':');out+=&hex(s.as_bytes());}
    out
}
fn path(p:&[u8],emit:bool){
    let file=Path::new(std::ffi::OsStr::from_bytes(p));
    let expected=file.with_extension("test.contract");
    let corpus=file.components().any(|c|c.as_os_str()=="corpus");
    assert_eq!(adapted::companion(file,false),Some(expected.clone()),"{file:?}");
    assert_eq!(adapted::companion(file,true),corpus.then(||expected.clone()));
    if emit {std::println!("P\t{}\t{}\t{}",hex(p),hex(expected.as_os_str().as_bytes()),corpus as u8)}
}
fn run(source:&str,errors:&[String],failures:&[String],announce:bool,file:&Path,emit:bool) {
    let case=script::Case{path:Some(file.into()),name:"fixture".into(),source:source.into()};
    READS.with_borrow_mut(|r|r.clone_from(&errors.to_vec()));
    let mut expected=vec![];
    let mut refused=vec![];
    for (flag,kind) in [(true,"refused"),(false,"false")] {
        let rust=original::directive(source,kind);
        let got=adapted::directive(source,flag).into_iter().map(|span|adapted::value(source,span)).collect::<Vec<_>>();
        assert_eq!(rust,got,"{source:?}");
        if flag {refused=rust} else {expected=rust}
    }
    let a=original::cases(file,"fixture",source);
    let logged=drain();
    let b=adapted::cases(file,"fixture",source);
    assert_eq!((&a,logged),(&b,drain()),"{source:?}");
    let c=original::check(&case,failures,announce);
    let printed=drain();
    let d=adapted::check(&case,failures,announce);
    assert_eq!((&c,&printed),(&d,&drain()),"{source:?}");
    if !emit {return}
    let checked=match &a {
        Ok(Some(s)) if s.is_empty()=>4,
        Ok(Some(_))=>0,
        Err(_) if refused.is_empty()=>1,
        Err(_) if errors.is_empty()=>2,
        Err(_)=>3,
        _=>unreachable!(),
    };
    let (status,index)=match &c {
        Ok(())=>(0,0),
        Err(s) if s.starts_with("property ")=>(1,expected.iter().position(|x|s==&format!("property {x:?} was expected false but was not falsified")).unwrap()),
        Err(s)=>(2,failures.iter().enumerate().position(|(i,x)|s==&format!("PROPERTY {x:?} is false at step {}: value{i}",i+1)).unwrap())
    };
    let rows=printed.iter().map(|s|{
        let i=s.rsplit_once(": value").unwrap().1.split_once(' ').unwrap().0.parse::<u8>().unwrap();
        format!("{i:02x}")
    }).collect::<String>();
    std::println!("D\t{}\t{}\t{}\t{}\t{}\t{checked}\t{}\t{status}\t{index}\tv{rows}",hex(source.as_bytes()),
                 pack(&expected),pack(&refused),pack(errors),pack(failures),announce as u8);
}
fn random(seed:&mut u64,n:usize)->usize{
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed>>32) as usize %n
}
fn main(){
    let rounds=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    if let Some(i)=std::env::args().nth(2) {SKIP.set(i.parse().unwrap()).unwrap();}
    let names=["","a","b","é","a\"b","a ","a.b","a/b","\t","bad"," ","\0"];
    let file=Path::new("corpus/test.contract");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let test=file.with_extension("test.contract");
    let _=std::fs::remove_file(&test);
    run("",&[],&[],false,file,false);
    for text in [b"\xff".as_slice(),b"bad properties",b"bad tests",b"bad script",b"one"] {
        std::fs::write(&test,text).unwrap();
        run("",&[],&[],true,file,false);
    }
    std::fs::write(&test,names.join("|")).unwrap();
    for p in ["",".","..","../x/..","/","/./..","a/","a//","a/.",".hidden","file.","../a.b.cr",
              "foo/./bar.test","x/y/..","/corpus//x.","...","a.b/c","corpus/test/.././",
              "corpus/..a","corpus/..a/","..a.z","corpus","x/corpus","x/mycorpus/z","x/corpus_test/file","/corpus/file.contract"] {
        path(p.as_bytes(),true);
    }
    path(b"corpus/\xff.a",true);
    for (source,m,f) in [
        ("// # expect property false \"a\"","",vec!["a","a","b"]),
        ("// # expect property false \"a\"\r\n// # expect property false \"a\"\n","oops",vec!["a","a"]),
        ("// # expect property false \"a\"\n// # expect property false \"b\"","",vec!["a"]),
        ("// # expect property refused \"b\"\n// # expect property refused \"a\"","abc",vec![]),
        ("// # expect property refused \"a\"","b",vec![]),
        ("// # expect property refused \"a\"","",vec![]),
        ("// # expect property refused \"\"","b",vec![]),
        ("// # expect property false \"é\"\n// # expect property false \"a\"","",vec!["a","é"]),
    ]{
        let errors=if m.is_empty(){vec![]} else {vec![m.to_string()]};
        run(source,&errors,&f.into_iter().map(str::to_string).collect::<Vec<_>>(),true,file,true);
    }
    let mut seed=1017;
    for i in 0..rounds {
        let mut source=String::new();
        let mut take=|xs:&[&str]|xs[random(&mut seed,xs.len())].to_string();
        let mut p=String::new();
        for _ in 0..i%5 {
            p+=&take(&["a",".","..","/","corpus","é","c.ef",""]);
            p+=&take(&["","/","//","."]);
            source+=&take(&["// # expect property ","// # expect property ","// # expect property ","// # Expect property "," // # expect property "]);
            source+=&take(&["false \"","refused \"","refused \"","false \"","false ","false  \""]);
            source+=&take(&names);
            source+=&take(&["\"\n","\"\r\n","\"","\n","\" \n","\"\r"]);
        }
        let messages=(0..i/5%3).map(|_|take(&names)).collect::<Vec<_>>();
        let failures=(0..i/13%4).map(|_|take(&names)).collect::<Vec<_>>();
        path(p.as_bytes(),false);
        let mut bytes=source.as_bytes().to_vec();
        if !bytes.is_empty(){
            let size=bytes.len();
            bytes[i%size]=(i%256) as u8;
        }
        let status=dt_ffi::dt_sidecar_load(2,true,&bytes).unwrap();
        assert_eq!(status,if std::str::from_utf8(&bytes).is_ok(){3}else{4});
        run(&source,&messages,&failures,i%2==0,file,i<40);
    }
}
