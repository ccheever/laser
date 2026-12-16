mod fw {include!("abi/watch.rs");}
use std::path::{PathBuf,Path};
use std::os::unix::ffi::OsStringExt;
include!("order_adapter.rs");
fn main() {
    let count:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed=0x61379942u32;
    let mut rand=|| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); seed as usize};
    let mut paths:Vec<PathBuf>=["","/","./","..","./foo","a","a-","a/b","a//b/","a/./b","a/../c","\n","é","/foo"].iter().map(PathBuf::from).collect();
    paths.push(std::ffi::OsString::from_vec(vec![255,0,1]).into());
    for i in 0..count {
        let unique=i%2==0;
        let n=rand()%11;
        let cases:Vec<_>=(0..n).map(|_|{
            let p=&paths[rand()%paths.len()];
            let t=if unique || rand()%3==0{None}else{Some(paths[rand()%paths.len()].as_path())};
            (p.as_path(),t)
        }).collect();
        let mut expected:Vec<_>=(0..n as u32).collect();
        expected.sort_by_key(|&j|cases[j as usize]);
        if unique {expected.dedup_by_key(|j|cases[*j as usize]);}
        let got=watch_order(cases.iter().copied(),unique);
        let a=paths[rand()%paths.len()].to_string_lossy();
        let b=paths[rand()%paths.len()].to_string_lossy();
        assert_eq!(params_key(&a,&b),format!("{a}{b}"));
        assert_eq!(got,expected,"{i} {cases:?}");
    }
    eprintln!("compared {count} path lists");
}
