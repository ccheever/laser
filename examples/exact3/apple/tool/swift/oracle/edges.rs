// A separate process supplies Cargo replies and environment variables.
// The executable is also the stand-in cargo, selected only by its child.
#![allow(unused,dead_code)]
use std::{path::{Path,PathBuf},fs,process::Command,env,io::Write,os::unix::ffi::OsStrExt};
use serde_json::json;
use exact_apple_tool::Result;
use inputs::*;

mod inputs { include!("headers.in"); }
mod raster { include!("raster.in"); }
mod sdui { include!("sdui.in"); }
mod core { include!("core.in"); }

fn strings(a:&[&str])->Vec<String>{a.iter().map(|s|s.to_string()).collect()}
fn frame(bytes:impl IntoIterator<Item=impl AsRef<[u8]>>)->Vec<u8>{
    let mut b=vec![];
    for v in bytes {
        let s=v.as_ref();
        b.extend((s.len() as u32).to_le_bytes());
        b.extend(s);
    }
    b
}
fn paths(header:String,paths:Vec<PathBuf>)->Vec<u8>{
    frame(std::iter::once(header.as_bytes()).chain(paths.iter().map(|p|p.as_os_str().as_bytes())))
}
fn mock() {
    let mut args=vec![b"cargo".to_vec(),env::var_os("CARGO_TARGET_DIR").unwrap().as_bytes().to_vec()];
    args.extend(env::args_os().skip(1).map(|s|s.as_bytes().to_vec()));
    fs::write("request",frame(args)).unwrap();
    std::io::stdout().write_all(&fs::read("reply").unwrap()).unwrap();
    if Path::new("nonzero").exists(){std::process::exit(3);}
}
fn main() {
    if env::args().nth(1).as_deref()==Some("rustc"){return mock()}
    if env::var_os("EDGE_CHILD").is_none(){
        let d=PathBuf::from(env::var_os("TMPDIR").unwrap()).join("edge");
        fs::create_dir_all(&d).unwrap();
        let bin=env::current_exe().unwrap();
        fs::copy(&bin,d.join("cargo")).unwrap();
        assert!(Command::new(bin).current_dir(&d).env("EDGE_CHILD","1").env("PATH",&d)
            .env_remove("EXACT_APPLE_WORKER").env_remove("EXACT_APPLE_ROW_RASTER").status().unwrap().success());
        return;
    }
    let dir=Path::new(".");
    for x in ["app.json","app.ibc","nonzero","request"]{let _=fs::remove_file(x);}
    let mut cases=vec![25,30,0,1,8,24,26,28];
    cases.extend((0..13).map(|i|25^(1<<i)));
    let mut seed=17u32;
    for _ in 0..40{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push((seed>>17)&8191);
    }
    for mask in cases {
        let b=|x|mask & (1u32<<x)!=0u32;
        let w=raster::worker_engine_enabled(b(0),b(1),b(2),b(3),b(4),b(5),b(6),b(7),b(8),b(9),b(10),b(11),b(12),dir);
        println!("{}",json!(["worker",mask,w]));
    }
    for doc in [r#"{}"#,r#"{"apple":{"rowRaster":true,"workerEngine":false}}"#,
        r#"{"apple":{"rowRaster":false,"workerEngine":true}}"#,
        r#"{"apple":{"rowRaster":true},"apple":null}"#,r#"{"apple":{"rowRaster":true,"rowRaster":0}}"#,
        r#"{"apple":{"row\u0052aster":true,"workerEngine":false}} trailing"#,
        r#"{"apple":{"row\u0052aster":true,"workerEngine":false}}"#,
        r#"{"apple":{"inner":{"rowRaster":true},"workerEngine":"true"}}"#,"{",""]{
        fs::write("app.json",doc).unwrap();
        for stage in 0..4 {
            let dev=stage&1!=0;
            let sim=stage&2!=0;
            let w=raster::worker_engine_enabled(true,false,false,true,true,false,false,false,false,false,false,dev,sim,dir);
            let r=raster::row_raster_enabled(true,dev,sim,dir);
            println!("{}",json!(["option",stage,doc,w,r]));
        }
    }
    for value in ["0","1","","true","01"] {
        for key in ["EXACT_APPLE_WORKER","EXACT_APPLE_ROW_RASTER"] {
            // This child has one thread and owns its environment.
            unsafe {env::set_var(key,value)}
        }
        let w=raster::worker_engine_enabled(true,false,false,true,true,false,false,false,false,false,false,true,true,dir);
        let r=raster::row_raster_enabled(true,false,false,dir);
        println!("{}",json!(["env",value,w,r]));
    }
    for mask in 0..16 {
        let b=|i|mask&(1i32<<i)!=0i32;
        if b(2){fs::write("app.ibc",b"").unwrap()}else{let _=fs::remove_file("app.ibc");}
        unsafe {env::set_var("EXACT_APPLE_ROW_RASTER",if b(3){"1"}else{"0"})}
        let (mut header,mut list)=(String::new(),vec![]);
        let pair=raster::attach_optional_bridges(dir,(b(0),b(1),true,true,true),Path::new("work/"),&mut header,&mut list);
        assert_eq!(pair,(b(2),b(3)));
        println!("{}",json!(["bridge",mask,paths(header,list)]));
    }
    for bytes in [&b""[..],b"/",b"a//",b"a b",b"x\xff\xe2\x81"] {
        let root=Path::new(std::ffi::OsStr::from_bytes(bytes));
        for enabled in [true,false] {
            let (mut header,mut list)=(String::new(),vec![]);
            sdui::attach(root,enabled,&mut header,&mut list);
            println!("{}",json!(["attach",bytes,enabled,if enabled{paths(header,list)}else{vec![]}]));
        }
    }
    let roots=Path::new("root");
    let output=Path::new("build/");
    let name="exact_sdui_host";
    let entry=|p:&str| json!({"reason":"compiler-artifact","target":{"name":name},"filenames":[5, ".a","foo.b",p,"alt.a"]}).to_string();
    let valid=entry("first.a");
    let more=entry("last.a");
    let mut docs=vec![valid.clone(),format!("junk\n{valid}\r\n{more}"),"".into(),"{".into(),
        valid.replace("reason","re\\u0061son"),valid.replace("first.a","foo.a/./"),
        valid.replace(name,"wrong"),valid.replace("first.a","foo/.a"),valid.replace("first.a","路径.a"),
        valid.replace("first.a","f\\u0069rst.a"),format!("{valid} garbage"),valid.replace("compiler-artifact","x"),
        format!("{{\"target\":false,{}",&valid[1..]),format!("{},\"target\":0}}",&valid[..valid.len()-1])];
    for i in 0..16{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut bytes=valid.as_bytes().to_vec();
        bytes[seed as usize%valid.len()]=b'x';
        docs.push(String::from_utf8(bytes).unwrap());
    }
    for (i,doc) in docs.into_iter().enumerate(){
        fs::write("reply",&doc).unwrap();
        let sim=i%2==0;
        let mut args=vec![];
        let result=sdui::link_if_selected(roots,true,sim,output,&mut args);
        let (error,answer)=match result{Ok(())=>(false,frame(args)),Err(e)=>(true,e.to_string().into_bytes())};
        println!("{}",json!(["reply",sim,doc,error,answer]));
        println!("{}",json!(["command",sim,fs::read("request").unwrap()]));
        println!("{}",json!(["core",doc,core::artifact_archive(&doc,name).map(|p|p.display().to_string())]));
    }
    fs::write("nonzero","").unwrap();
    let e=sdui::build_archive(roots,"T",output).unwrap_err();
    println!("{}",json!(["exit",2,e.to_string()]));
    fs::remove_file("cargo").unwrap();
    let e=sdui::build_archive(roots,"T",output).unwrap_err();
    println!("{}",json!(["exit",1,e.to_string()]));
}
