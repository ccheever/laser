use std::fmt::Write;
use std::{path::{Path,PathBuf},os::unix::ffi::OsStrExt,collections::BTreeMap};
include!("abi/packages.rs");
mod codegen { PASCAL }
PROVIDER
#[derive(Default)]
struct Packages {providers:Vec<Provider>}
fn claim<'a>(id:&'a str,seen:&mut BTreeMap<String,&'a str>)->Result<String,String>{
    let slug=id.strip_prefix("local/").unwrap();
    CLAIM
    Ok(module)
}
fn field(v:&mut Vec<u8>,s:impl AsRef<[u8]>) {
    let s=s.as_ref();
    v.extend((s.len() as u32).to_le_bytes());
    v.extend(s);
}
fn path(v:&mut Vec<u8>,s:&Path){field(v,s.as_os_str().as_bytes());}
fn args(v:&mut Vec<u8>,list:&[String]){for x in list {field(v,x);}}
fn hex(v:&[u8])->String{v.iter().map(|x|format!("{x:02x}")).collect()}
fn emit(name:&str,mode:u8,s:&[u8],want:&[u8]){
    println!("{name}\t{mode:02x}{}\t{}",hex(s),hex(want));
}
fn assert_call(index:usize,name:&str,mode:u8,s:&[u8],want:&[u8],
               call:fn(u8,&[u8],&mut [u8])->Result<i64,ffi::LaserError>){
    let mut dst=vec![0xab;want.len()+1];
    let n=call(mode,s,&mut dst[..want.len()]);
    if n!=Ok(want.len() as i64) || &dst[..want.len()]!=want || dst[want.len()]!=0xab {
        panic!("{name} #{index} mode {mode} input {}: {n:?} got {} expected {}",hex(s),hex(&dst),hex(want));
    }
}
struct Build<'a>{out:&'a Path,compiled:std::cell::RefCell<Vec<Vec<PathBuf>>>}
impl Build<'_>{
    fn compile(&self,_:&str,files:&[PathBuf],_:&[String],_:bool,_:&[String])->Result<(),String>{
        self.compiled.borrow_mut().push(files.to_vec());
        Ok(())
    }
}
mod fs {
    pub fn write(_: &std::path::Path,_:&str)->std::io::Result<()>{Ok(())}
}
impl Packages{
    fn jobs(&self,out:&Path,separate:bool)->Result<Vec<u8>,String>{
        let ctx=Build{out,compiled:Default::default()};
        let mut registry=String::new();
        let mut args=Vec::new();
        let (search,app_flags)=(vec![],vec![]);
        COMPILE
        let mut answer=Vec::new();
        let compiled=ctx.compiled.into_inner();
        for (((provider,line),arg),paths) in self.providers.iter().zip(registry.split_inclusive('\n')).zip(args).zip(compiled){
            field(&mut answer,&provider.module);
            field(&mut answer,line);
            field(&mut answer,arg);
            field(&mut answer,&provider.bindings);
            let mut v=vec![];
            for p in paths{path(&mut v,&p);}
            field(&mut answer,v);
        }
        Ok(answer)
    }
}
fn provider_case(k:usize,mode:u8)->(Vec<u8>,Vec<u8>){
    let mut result=Packages::default();
    let mut seen=BTreeMap::new();
    let mut db=vec![];
    let mut data=vec![];
    let mut directories=vec![];
    let id1=format!("local/item-{}",k%123457);
    let id2=format!("local/next-{}",k%701);
    let dir=["","tmp","tmp/","tmp//","É","/tmp/√","x\nz"][k%7];
    let out=Path::new(dir);
    let target=if k%2==0 {"ios".to_string()}else{"macos".to_string()};
    let folder=if k%9==0 {Path::new(std::ffi::OsStr::from_bytes(b"\xff")).to_owned()}else{out.to_owned()};
    let count=if mode==1 {1} else {k%3};
    for id in [&id1,&id2].into_iter().take(count){
        let module=claim(id,&mut seen).unwrap();
        let bindings=format!("Swift {k}\r\n💡");
        let paths=&["a.swift","x/b.swift","/absolute",""][..(k/3)%5];
        let mut sources=Vec::new();
        PATHS
        field(&mut data,id);
        field(&mut data,&module);
        path(&mut data,&folder);
        field(&mut data,&target);
        field(&mut data,&bindings);
        for p in paths {field(&mut data,p);}
        PUBLISH
        let row=result.providers.last().unwrap();
        field(&mut db,id);
        field(&mut db,&row.module);
        path(&mut db,&row.directory);
        path(&mut directories,&row.directory);
        field(&mut db,&row.bindings);
        let mut v=vec![];
        for p in &row.sources{path(&mut v,p);}
        field(&mut db,v);
    }
    if mode==1 {return (data,db);}
    let mut s=Vec::new();
    let want=if mode==0{
        let id3=format!("local/item{}",k%123457);
        let id=match (k/3)%4{0=>&id1,1=>&id2,2=>&id3,_=>"local/a-long-name"};
        field(&mut s,id);
        let (tag,text)=match claim(id,&mut seen){Ok(v)=>(0,v),Err(e)=>(1,e)};
        let mut v=vec![tag];
        v.extend(text.as_bytes());
        v
    }else{
        path(&mut s,out);
        if mode==2 {directories}else{result.jobs(out,mode==4).unwrap()}
    };
    s.extend(db);
    (s,want)
}
fn main(){
    let stress=std::env::args().nth(1).is_some();
    let mut state=1024u32;
    let mut compiler_jobs=0usize;
    let mut discovery=0usize;
    let mut native=0usize;
    let mut stage=0usize;
    let mut providers=0usize;
    for index in 0..if stress {1_000_000} else {45} {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        let mode=(index%5) as u8;
        let k=if stress {state as usize}else{index};
        let (s,v)=provider_case(k,mode);
        if stress{assert_call(index,"providers",mode,&s,&v,ffi::at_packages_providers);}
        else{emit("providers",mode,&s,&v);}
        providers+=1;
        let (mode,s,v)=staging::case(k);
        if stress{assert_call(index,"stage",mode,&s,&v,ffi::at_packages_stage);}
        else{emit("stage",mode,&s,&v);}
        stage+=1;

        let (mode,s,v)=admission::case(k);
        if stress{assert_call(index,"native",mode,&s,&v,ffi::at_packages_native);}
        else{emit("native",mode,&s,&v);}
        native+=1;
        package_job::compare(index,k,stress);
        requested::compare(index,k,stress);
        sdk_jobs::compare(index,k,stress);
        if stress {
            for i in 0..5{
                jobs::probe(index*5+i,k,true);
                compiler_jobs+=1;
            }
        }else{jobs::probe(index,k,false);}
        filesystem::compare(index,if stress{k}else{index*33},stress);discovery+=1;

    }
    if !stress{for k in [84,85,86,127,128,129,171,172,173,49,54,66,78,90]{
        sdk_jobs::compare(k,k,false);
    }}
    if stress{println!("compiler_jobs {compiler_jobs}");}
    if stress{println!("sdk_store {native}");println!("swiftpm {native}");}
    if stress{println!("discovery {discovery}");}
    if stress{println!("native {native}");}
    if stress{println!("stage {stage}");}
    if stress{println!("package_jobs {}",providers*4);}
    if stress{println!("requested {providers}");}
    if stress{println!("providers {providers}");}
}
mod admission {
    use super::{Path, PathBuf};
    mod exact_module_schema {pub enum Target{Ios}}
    mod exact_plan {pub struct Plan(pub bool,pub Option<String>);}
    mod local {
        pub struct Packages(pub bool);
        impl Packages {pub fn selected(&self)->bool{self.0}}
        pub fn resolve(p:&super::exact_plan::Plan,_:&super::Path,_:super::exact_module_schema::Target)->Result<Packages,String>{
            if let Some(e)=&p.1 {return Err(e.clone())}
            Ok(Packages(p.0))
        }
    }
    SELECT_BODY
    pub fn case(k:usize)->(u8,Vec<u8>,Vec<u8>){
        use std::os::unix::ffi::OsStrExt;
        let dir=format!("/workspace/{k}");
        let app_dir=match k%9{
            0=>Path::new(""),
            1=>Path::new("/"),
            2=>Path::new("abc/"),
            3=>Path::new(std::ffi::OsStr::from_bytes(b"bad-\xff")),
            _=>Path::new(&dir)
        };
        let mode=(k%4) as u8;
        if mode==0{
            ROOT_BODY
            return (mode,app_dir.as_os_str().as_bytes().to_vec(),mod_dir.as_os_str().as_bytes().to_vec());
        }
        if mode==1{return (1,vec![],vec![2]);}
        let m=k/4;
        let err=(mode==2).then(||format!("missing {k} ∆"));
        let (sel,c,r)=(m&1!=0,m&2!=0,m&4!=0);
        let s=match &err{Some(e)=>e.as_bytes().to_vec(),None=>vec![sel as u8,c as u8,r as u8]};
        let mut v=vec![];
        match select(&exact_plan::Plan(sel,err),app_dir,c,r){
            Ok(_)=>v.push(0),
            Err(e)=>{v.push(1);v.extend(e.as_bytes());}
        }
        (mode,s,v)
    }
}

