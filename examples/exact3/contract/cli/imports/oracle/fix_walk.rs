use std::collections::HashSet;
use std::path::{Path,PathBuf};
use std::os::unix::ffi::OsStrExt;
mod cli_k {pub mod fix_walk {include!("abi/fix_walk.rs");}}
#[derive(Debug,PartialEq)]
enum Origin { App, Other }
#[derive(Debug)]
struct Unit {targets:Vec<usize>,parts:Vec<Part>}
#[derive(Debug)]
struct Part {unit:usize}
#[derive(Debug)]
struct Sources {origins:Vec<Origin>}
#[derive(Debug)]
struct UseFix {unit:usize,path:PathBuf,lines:Vec<()>,brings:Vec<usize>}
#[derive(Debug)]
struct Loader<'a> {app_root:&'a Path,sources:Sources,units:Vec<Unit>,fixes:Vec<UseFix>}
include!("fix_methods.rs");

fn main() {
    let count:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let record=std::env::args().any(|arg|arg=="--record");
    let mut state=9157u64;
    let mut next=|n:usize| {
        state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state>>32) as usize%n
    };
    let paths:&[&[u8]]=&[b"/app",b"/app/a",b"/app//./x",b"/apple",b"/app/../x",b"/app/\xff",b"/app/\0x",
        b"/other",b".",b"./app",b"app",b"app/a",b"",b"/",b"../app",b"app/./",b"/./app",b"/app/..",b"./"];
    let path=|i:usize| Path::new(std::ffi::OsStr::from_bytes(paths[i]));
    let mut allowed=0;
    let mut excluded=0;
    for sample in 0..count {
        let n=next(10);
        let reached=next(n+1);
        let root=path(if next(3)==0 {next(paths.len())} else {0});
        let mut g=Loader {app_root:root,sources:Sources{origins:vec![]},units:vec![],fixes:vec![]};
        for _ in 0..n {
            g.sources.origins.push(if next(4)==0 {Origin::Other} else {Origin::App});
            let targets=(0..next(3)).map(|_|next(n)).collect();
            let parts=(0..next(2)).map(|_|Part{unit:next(n)}).collect();
            g.units.push(Unit{targets,parts});
        }
        for _ in 0..next(2*n+1) {
            let unit=next(n);
            let path=path(next(paths.len())).to_owned();
            let lines=vec![();next(3)];
            let brings=(0..next(4)).map(|_|next(n)).collect();
            g.fixes.push(UseFix{unit,path,lines,brings});
        }
        let expected=g.stock(reached);
        let (seen,write)=g.reached_with_fixes(reached);
        if record {
            let hex=|p:&[u8]| p.iter().map(|b|format!("{b:02x}")).collect::<String>();
            let mut edges=vec![];
            let ends:Vec<_>=g.units.iter().map(|u|{edges.extend(u.loads());edges.len()}).collect();
            let mut paths=vec![];
            let mut added=Vec::<usize>::new();
            let mut fixes=vec![];
            for f in &g.fixes {
                paths.extend_from_slice(f.path.as_os_str().as_encoded_bytes());
                added.extend(&f.brings);
                fixes.extend([f.unit,f.lines.len(),paths.len(),added.len()]);
            }
            let origins:Vec<_>=g.sources.origins.iter().map(|o|u8::from(*o==Origin::App)).collect();
            let mask:Vec<_>=(0..n).map(|i|u8::from(expected.contains(&i))).collect();
            let flags:Vec<_>=g.fixes.iter().map(|f| u8::from(expected.contains(&f.unit) && !f.lines.is_empty()
                && g.sources.origins[f.unit]==Origin::App && f.path.starts_with(root))).collect();
            println!("{reached}\t{}\t{}\t{ends:?}\t{edges:?}\t{}\t{fixes:?}\t{added:?}\t{}\t{}",hex(root.as_os_str().as_encoded_bytes()),hex(&origins),hex(&paths),hex(&mask),hex(&flags));
        }
        for (i,&flag) in seen.iter().enumerate() {
            assert_eq!(flag,expected.contains(&i) as u8,"sample {sample} prefix {reached} {g:?}");
        }
        for (i,fix) in g.fixes.iter().enumerate() {
            let ok=expected.contains(&fix.unit) && !fix.lines.is_empty()
                && g.sources.origins[fix.unit]==Origin::App && fix.path.starts_with(root);
            assert_eq!(write[i],ok as u8,"sample {sample} prefix {reached} {g:?}");
            if ok {allowed+=1} else {excluded+=1}
        }
    }
    if !record {println!("{count} graphs {allowed} writable {excluded} excluded");}
}
