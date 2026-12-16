// Compare the installed I/O driver with the pinned source on a real volume.
// Use the same tree and swap order each pair. Keep correctness checks outside
// timed intervals. No sorting, filtering or normalization of the answers.
use std::{fs,path::{Path,PathBuf},time::Instant,collections::BTreeSet};
mod bridge {
    include!("abi/packages.rs");
    DIRECTORY_DRIVER
    INTERFACE_DRIVER
}
mod stock {
    use super::*;
    DISCOVERY_BODY
    SDK_ENTRIES
    pub fn stage(out:&Path)->Result<(),String>{
        INTERFACE_BODY
        Ok(())
    }
}
fn elapsed<T>(f:impl FnOnce()->T)->(T,u128){
    let t=Instant::now();
    let result=f();
    (result,t.elapsed().as_nanos())
}
fn compare(app:&Path,swift:bool,tag:&str,size:usize,reps:usize){
    let root=app.join("modules/apple");
    let native=||if swift{stock::discover_swift_sources(app)}else{stock::entries(&root)};
    let port=||bridge::directory(app,&root,swift);
    let expected=native();
    assert_eq!(expected,port(),"{tag} {size}");
    if reps==0{return;}
    assert_eq!(expected.unwrap().len(),size);
    for i in 0..reps{
        let ((k,kt),(r,rt))=if i%2==0{(elapsed(port),elapsed(native))}
            else{let r=elapsed(native);(elapsed(port),r)};
        assert_eq!(k,r);
        println!("{tag} {size} {kt} {rt}");
    }
}
fn main(){
    let app=Path::new("scale").canonicalize().unwrap();
    let root=app.join("modules/apple");
    let reset=||{
        if root.exists(){fs::remove_dir_all(&root).unwrap();}
        fs::create_dir_all(&root).unwrap();
    };
    compare(&app,true,"absent",0,0);
    for n in [200,1000,3000] {
        reset();
        for i in (0..n).rev(){fs::write(root.join(format!("Source{i:04}.swift")),[]).unwrap();}
        compare(&app,true,"discovery",n,9);
        compare(&app,false,"entries",n,9);
    }
    reset();
    for s in ["Frameworks/a.swift","FrameworksX/b.swift","Framework/c.swift",
              "frameworks/d.swift","sub/Frameworks/e.swift","a!/a.swift","a/b.swift",
              "a-b.swift",".hidden.swift","apple/launch/n.swift","apple/launcher/x.swift"]{
        let p=root.join(s);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p,[]).unwrap();
    }
    compare(&app,true,"names",0,0);
    reset();
    for i in 0..96{fs::create_dir(root.join(format!("d{i}"))).unwrap();}
    let deep=(0..120).fold(root.clone(),|p,_|p.join("d"));
    fs::create_dir_all(&deep).unwrap();
    fs::write(deep.join("a.swift"),[]).unwrap();
    compare(&app,true,"deep",1,3);
    for target in [root.clone(),app.clone(),deep.join("a.swift"),root.join("missing")]{
        let p=root.join("alias");
        std::os::unix::fs::symlink(target,&p).unwrap();
        compare(&app,true,"alias",0,0);
        compare(&app,false,"sdk-alias",0,0);
        fs::remove_file(p).unwrap();
    }
    let api=app.join("HostAPI");
    let modules=["ExactModules","ExactAppModules","ExactRegistration"]
        .map(|s|format!("{s}.swiftinterface"));
    let stage=||bridge::interfaces(&app,&api);
    assert_eq!(stock::stage(&app),stage());
    for size in [0,16383,16384,16385,1048576,4194304]{
        let body:Vec<u8>=(0..size).map(|i|(i%251) as u8).collect();
        for name in &modules {fs::write(app.join(name),&body).unwrap();}
        stage().unwrap();
        for name in &modules {assert_eq!(fs::read(api.join(name)).unwrap(),body);}
        for i in 0..5{
            let rust=||stock::stage(&app).unwrap();
            let k=||stage().unwrap();
            let (kt,rt)=if i%2==0{(elapsed(k).1,elapsed(rust).1)}
                else{let rt=elapsed(rust).1;(elapsed(k).1,rt)};
            println!("interfaces {size} {kt} {rt}");
        }
        for name in &modules {fs::write(api.join(name),vec![254;size]).unwrap();}
        stage().unwrap();
        for name in &modules {assert_eq!(fs::read(api.join(name)).unwrap(),body);}
    }
}
