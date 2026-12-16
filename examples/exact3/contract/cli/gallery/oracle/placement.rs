use std::path::{Component as Part,Path};
#[path="abi/placement.rs"] mod place;
mod stock {
    use super::*;
    include!("stock_place.in");
    pub fn expected(a:&Path,b:&Path,repo:Option<&Path>)->(String,u32){
        let code=match scope(a,b,repo) {
            Ok(())=>0,
            Err(e) if e.contains("own directory")=>1,
            Err(e) if e.contains("never among sources")=>2,
            Err(e)=>panic!("{e}"),
        };
        (relative(a,b),code)
    }
}
#[path="abi/catalog.rs"] mod path_keys;
include!("placement_adapter.rs");

fn check(a:&Path,b:&Path,repo:Option<&Path>,show:bool){
    let (path,code)=stock::expected(a,b,repo);
    assert_eq!(relative(a,b),path);
    assert_eq!(placement_code(a,b,repo),code,"{a:?} {b:?} {repo:?}");
    if show {
        let (x,y)=path_ids(a,b);
        let mut text=vec![];
        let mut ends=vec![];
        for v in b.components(){
            text.extend_from_slice(v.as_os_str().to_string_lossy().as_bytes());
            ends.push(text.len());
        }
        let depth=repo.map_or(u32::MAX,|p|p.components().count() as u32);
        println!("{x:?}\t{y:?}\t{ends:?}\t{text:?}\t{depth}\t{code}\t{:?}",path.as_bytes());
    }
}
fn main(){
    let inputs=[
        ("/a/b/target/g","/a/b/apps/x/app.forma",None),
        ("/a","/a",None),("/a","/",None),("/a","/a/target",None),
        ("/a","/a/node_modules/x",Some("/a")),("/a","/a/target/x",Some("/a/target")),
        ("/a/target/app","/a/target/app/x",None),("/a/target/app","/a/target/app/x",Some("/a")),
        ("/a","/x/target/g",None),("/a","/x/faketarget",None),
        ("/a","/a/target2",None),("/a","/a/n/target/t",Some("/a/n")),
        ("a","a/b",None),("a","a/target",None),("a","target/b",None),
        ("","",None),("a","/a/target",None),("/a","a",None),
        ("x/y","z",None),("x","",None),("","a",None),("","a/b",None),
        ("/a///./x","/a/../π/target/日本",Some("/a")),
    ];
    for (a,b,repo) in inputs { check(Path::new(a),Path::new(b),repo.map(Path::new),true); }
    #[cfg(unix)] {
        use std::os::unix::ffi::OsStrExt;
        use std::ffi::OsStr;
        check(Path::new(OsStr::from_bytes(b"/\xff")),Path::new(OsStr::from_bytes(b"/\xfe/node_modules")),None,true);
    }
    for ours in [false,true] {
        for link in [false,true] {
            assert_eq!(place::cli_gallery_overwrite(ours,link).unwrap(),!(link||!ours));
        }
    }
    let mut seed=981u32;
    let mut path=||{
        let mut p=std::path::PathBuf::from("/");
        for _ in 0..(seed>>13)%8 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            p.push(["a","é","x","target","node_modules",".."][(seed>>10) as usize%6]);
        }
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        p
    };
    let mut count=0;
    for _ in 0..std::env::var("GALLERY_COUNT").ok().map(|s|s.parse::<usize>().unwrap()).unwrap_or(1_000_000) {
        count+=1;
        let a=path();
        let b=path();
        for repo in b.ancestors().map(Some).chain([None]) {check(&a,&b,repo,false);}
    }
    println!("seed 981 paths {count}");
}
