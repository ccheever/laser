// Compare path materialization as well as the ordered ID result.
// Input paths are already borrowed at the snapshot/resolver boundary.
use std::{hint::black_box, path::{Path,PathBuf}, time::Instant};
mod ci { include!(concat!(env!("W"),"/abi/catalogue.rs")); }
include!(concat!(env!("W"),"/storage_adapter.rs"));

fn rust(paths:&[PathBuf])->Vec<PathBuf> {
    let mut rows=paths.to_vec();
    rows.sort();
    rows.dedup();
    rows
}

fn main(){
    let args:Vec<_>=std::env::args().collect();
    let n:usize=args[2].parse().unwrap();
    let cycles:usize=args[3].parse().unwrap();
    let paths:Vec<_>=(0..n).map(|i|{
        let id=i.wrapping_mul(37)%(n*3/4);
        let sep=if i%3==0 {"/./"} else {"/"};
        PathBuf::from(format!("/work/{:02}{sep}package_{id}/Cargo.toml",id%11))
    }).collect();
    let (raw,keys)=pack_paths(paths.iter().map(PathBuf::as_path));
    let mut ids=vec![0;keys.len()];
    if args[1]=="verify" {
        let expected=rust(&paths);
        let linked=shared_paths(&paths,false);
        let count=initialized(ci::at_catalogue_shared_watch(&raw,&keys,false,&mut ids).unwrap());
        assert_eq!(count,expected.len());
        assert_eq!(linked.len(),expected.len());
        for (i,path) in expected.iter().enumerate(){
            assert_eq!(linked[i].as_os_str(),path.as_os_str());
            assert_eq!(paths[ids[i] as usize].as_os_str(),path.as_os_str());
        }
        return;
    }
    let start=Instant::now();
    for _ in 0..cycles {
        match args[1].as_str(){
            "rust"=>{black_box(rust(black_box(&paths)));},
            "linked"=>{black_box(shared_paths(black_box(&paths),false));},
            "ids"=>{
                let count=ci::at_catalogue_shared_watch(black_box(&raw),black_box(&keys),false,&mut ids).unwrap();
                black_box(&ids[..initialized(count)]);
            },
            _=>panic!("unknown benchmark"),
        }
    }
    println!("{}",start.elapsed().as_nanos());
}
