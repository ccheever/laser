use std::{cell::RefCell, path::{Path,PathBuf},os::unix::ffi::OsStrExt};
use super::{field,args,ffi,assert_call};
type Result<T>=std::result::Result<T,String>;
#[derive(Default)]
struct Calls { mode:u8, trace:Vec<u8>, help:String, argv:Vec<String> }
thread_local! {static CALLS:RefCell<Calls>=Default::default();}
fn note(id:u8){CALLS.with(|q|q.borrow_mut().trace.push(id));}
mod fs {
    use super::Path;
    pub fn create_dir_all(_: &Path)->std::io::Result<()> {
        super::CALLS.with(|q|{let mut q=q.borrow_mut();let id=if q.mode==1{3}else{6};q.trace.push(id);});
        Ok(())
    }
    pub fn read(_:impl AsRef<Path>)->std::io::Result<Vec<u8>> {Ok(vec![])}
    pub fn write(_:impl AsRef<Path>,_:Vec<u8>)->std::io::Result<()> {Ok(())}
}
fn run(_: &str,v:&[String])->Result<String>{
    CALLS.with(|q|{
        let mut r=q.borrow_mut();
        let code=if v==["swiftc","-help-hidden"]{if r.mode==0{1}else{8}}
            else if v==["clang","-cc1","--help"]{2}else{5};
        r.trace.push(code);
        r.argv=v.to_owned();
        Ok(r.help.clone())
    })
}
fn run_swift(v:&[String],_:&Path)->Result<()>{
    note(9);CALLS.with(|q|q.borrow_mut().argv=v.to_owned());Ok(())
}
fn swift_module_cache(dir:&Path)->PathBuf{dir.join("cache")}
fn strings(v:&[&str])->Vec<String>{v.iter().map(|s|s.to_string()).collect()}
REUSE_IMPLEMENTATION

pub fn probe(index:usize,k:usize,stress:bool){
    let name=format!("Kit{}",k%98765);
    let folder=format!("pkg/{}/",k%54321);
    let dir=match k%6 {0=>"",1=>"d//./",2=>"/",3=>"é",4=>"out",_=>&folder};
    let out=Path::new(dir);
    let help=match (k/6)%10{
        0=>"-explicit-module-build -cache-compile-job -cas-path -pch-output-dir",
        1=>"-fcache-compile-job -fcas-path",
        2=>"-explicit-module-build\t-cache-compile-job\u{2009}-cas-path\n-pch-output-dir",
        3=>"-fcache-compile-jobx",4=>"-cas-path -cache-compile-job",
        5=>"-explicit-module-build -cache-compile-job -cas-path\u{2029}",
        6=>"-explicit-module-build -cache-compile-job -pch-output-dir",
        7=>"-explicit-module-build -cas-path -pch-output-dir",
        8=>"-cache-compile-job -cas-path -pch-output-dir",
        _=>&name,
    };
    let mut flags=strings(&["swiftc","-I",dir,&name]);
    if (k/36)%2!=0{flags.push("-cache-compile-job".into());}
    if k%3==0{flags.push("-I".into());}
    let files=[PathBuf::from(format!("{name}.swift"))];
    let mode=(index%5) as u8;
    CALLS.with(|q|*q.borrow_mut()=Calls{mode,help:if mode<3{help.into()}else{String::new()},..Calls::default()});
    let mut cmd=vec![];
    match mode{
        0=>cmd=cache_flags(out).unwrap(),
        1=>{
            let p=sdk_directory(out,&name,&mut cmd).unwrap();
            let mut data=vec![0u8;dir.len()+name.len()+32];
            let n=ffi::at_packages_sdk_directory(dir.as_bytes(),name.as_bytes(),&mut data).unwrap();
            assert_eq!(p.as_os_str().as_bytes(),&data[..n as usize],"sdk path {k}");
        }
        2=>{clock_object(out,&flags).unwrap();cmd=CALLS.with(|q|q.borrow().argv.clone());}
        3=>cmd=host_command(out,&flags,&files).unwrap().0,
        _=>{host_object(out,&flags,&files).unwrap();cmd=CALLS.with(|q|q.borrow().argv.clone());}
    }
    let trace=CALLS.with(|q|q.take().trace);
    let split=if mode<3 {trace.len()} else {2};
    let check=|op:u8,s:&[u8],answer:&[u8]|{
        if stress {assert_call(index,"reuse",op,s,answer,ffi::at_packages_reuse);}
        else{super::emit("reuse",op,s,answer);}
    };
    check(mode,&[],&trace[..split]);
    let mut wanted=vec![];
    args(&mut wanted,&cmd);
    if mode>=3{
        check(mode+2,&wanted,&trace[split..]);
        let mut s=(flags.len() as u32).to_le_bytes().to_vec();
        field(&mut s,dir);
        for p in [out.join("HostAPI"),out.join("ExactHost.o")] {field(&mut s,p.as_os_str().as_bytes());}
        args(&mut s,&flags);field(&mut s,files[0].as_os_str().as_bytes());
        assert_call(index,"host",0,&s,&wanted,ffi::at_host_object);
        if stress{
            let mut input=vec![];
            field(&mut input,&wanted);
            CALLS.with(|q|q.borrow_mut().help=help.into());
            let extra=cache_flags(out).unwrap();
            args(&mut input,&extra);
            if !cmd.iter().any(|a|a=="-cache-compile-job"){args(&mut wanted,&extra);}
            check(7,&input,&wanted);
        }
    }else if mode!=1{
        let mut s=vec![];
        field(&mut s,help);field(&mut s,out.join("cache").as_os_str().as_bytes());field(&mut s,dir);
        if mode==2 {args(&mut s,&flags);}
        assert_call(index,"driver",mode/2,&s,&wanted,ffi::at_packages_driver);
    }
}
