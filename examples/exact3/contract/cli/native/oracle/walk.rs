use contract::native;
use std::{fs, path::Path};
use serde_json::json;
#[allow(dead_code)]
#[path="abi/walk.rs"]
mod walk_abi;
#[path="adapter/walk.rs"]
mod transport;

// Replace the filesystem only in a copy of the pinned app_text body.
// One root with one entry. Its optional child directory has one file.
// Input fields belong to the test, including the simulated read outcome.
mod virtual_tree {
    #[derive(Clone,Copy)]
    pub struct Path<'a>{pub name:&'a str,pub dir:bool,pub contents:&'a [u8],pub level:u8}
    impl<'a> Path<'a>{
        pub fn path(&self)->Self{*self}
        pub fn file_name(&self)->&'a std::ffi::OsStr{std::ffi::OsStr::new(if self.level==1{self.name}else{"inner.rs"})}
        pub fn is_dir(&self)->bool{self.dir&&self.level==1}
    }
    mod std {
        pub mod fs{
            use super::super::Path;
            pub fn read_dir<'a>(dir:&Path<'a>)->Result<Vec<Result<Path<'a>,()>>,()>{
                Ok(vec![Ok(Path{level:dir.level+1,..*dir})])
            }
            pub fn read_to_string(file:&Path)->Result<String,()>{
                String::from_utf8(file.contents.to_vec()).map_err(|_|())
            }
        }
        pub use ::std::ffi;
    }
    // REFERENCE
}
fn sample(name:&str,dir:bool,bytes:&[u8],record:bool){
    let expected=virtual_tree::app_text(&virtual_tree::Path{name,dir,contents:bytes,level:0});
    let mut state=[0;3];
    let mut dst=vec![0;bytes.len()+1];
    let mut answer=Vec::new();
    let mut seen=[false;3];
    let mut reply=0;
    let mut data=&[][..];
    let mut trace=Vec::new();
    for _ in 0..24 {
        let op=walk_abi::cli_app_text(reply,data,&mut state,&mut dst).unwrap();
        if record{trace.push(json!([reply,data,op,state[1],state[2]]));}
        data=&[];
        reply=0;
        let depth=state[1] as usize;
        match op {
            0=>{
                assert_eq!(answer,expected.as_bytes(),"name {name:?} dir {dir} bytes {bytes:?}");
                if record{println!("{}",json!([trace,expected]));}
                return
            },
            1=>reply=1,
            2=>{reply=u32::from(!seen[depth]);seen[depth]=true;}
            3=>{data=if depth==1{name.as_bytes()}else{b"inner.rs"};reply=u32::from(depth==1&&dir);}
            4=>{data=bytes;reply=1;}
            5=>{},
            6=>answer.extend_from_slice(&dst[..state[2] as usize]),
            _=>panic!("bad request {op}"),
        }
    }
    panic!("walk did not finish for {name:?}");
}

fn physical(root:&Path) {
    if root.exists(){fs::remove_dir_all(root).unwrap();}
    assert_eq!(native::app_text(root),transport::app_text(root));
    fs::create_dir_all(root).unwrap();
    for (i,name) in ["a.contract","a.ts","a.mjs","a.js","a.rs","a.css",".hidden.js","broken.ts","lib.rs"].iter().enumerate(){
        let path=root.join(name);
        if *name=="broken.ts"{fs::write(path,[255]).unwrap()}else{fs::write(path,format!("content {i}\n")).unwrap()}
    }
    for name in ["target","dist","node_modules",".git","child","child/d"] {
        let dir=root.join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("main.rs"),name).unwrap();
    }
    assert_eq!(native::app_text(root),transport::app_text(root));
    fs::remove_dir_all(root).unwrap();
}

fn main(){
    physical(Path::new("native-walk-corpus"));
    let names=[".contract",".ts",".mjs",".js",".rs","z.contract","a.ts","a.mjs","a.js","a.rs",
        "a.js.map","a.JS","TS","ts","x","..",".git","target","node_modules","dist","targets","distx","α.js","","x.contracts"];
    if let Some(n)=std::env::args().nth(1){
        let mut seed=731u32;
        let mut count=0;
        for _ in 0..n.parse::<u32>().unwrap(){
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let v=names[(seed>>9) as usize%names.len()];
            let name=if seed&4==0 {format!("m{seed}{v}")} else {v.to_owned()};
            let bytes=if seed&8==0 {seed.to_le_bytes().to_vec()} else {format!("{seed}\0\r\né").into_bytes()};
            sample(&name,seed&1==0,&bytes,false);
            count+=1;
        }
        println!("{count}");
        return;
    }
    for name in names {
        for dir in [true,false] {sample(name,dir,b"line\n",true);}
    }
    sample("bad.js",false,&[0xff],true);
    sample("empty.rs",false,b"",true);
}
