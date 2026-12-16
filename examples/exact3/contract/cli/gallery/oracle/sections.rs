include!("measurement.in");
#[path="abi/gallery.rs"] mod gallery;
#[path="abi/placement.rs"] mod place;
use std::path::{Path,Component as Part};
mod original {
    use super::*;
    use std::fmt::Write;
    use std::collections::HashSet;
    include!("gallery.in");
    include!("stock_place.in");
    pub fn quote(s:&str)->String{literal(s)}
    pub fn git(s:&[u8])->bool{ignored(s).unwrap()}
    pub fn path(a:&Path,b:&Path)->String{relative(a,b)}
}
#[path="abi/catalog.rs"] mod path_keys;
include!("placement_adapter.rs");

mod retry {
    include!("generate_cases.rs");
    pub fn run(k:bool,events:&[u32])->(Vec<u32>,Vec<u8>){
        let mut cells:Vec<Cell>=(0..4).map(|i|Cell{refused:(i%2==0).then(String::new)}).collect();
        let trace=RefCell::new(Vec::new());
        if k {
            let mut state=[0u64;4];
            let mut event=0;
            loop {
                let refused:Vec<_>=cells.iter().map(|c|c.refused.is_some() as u8).collect();
                let op=engine::cli_generate(&refused,event,&mut state).unwrap();
                if op==3 {break}
                assert!(op==1 || op==2);
                let id=state[2] as usize;
                trace.borrow_mut().push(if op==1 {1}else{10+id as u32});
                event=events[trace.borrow().len()-1];
                if event!=1 {
                    let errors=[Error{message:"error".into(),code:event}];
                    if op==2 {
                        let warnings:Vec<_>=errors.iter().map(|e| e.is_warning() as u8).collect();
                        let at=engine::cli_gallery_first_error(&warnings).unwrap() as usize;
                        cells[id].refused=Some(line_of(&errors[at].message));
                        event=2;
                    }else{
                        let (m,u)=refuse(&errors,&(),&Source{text:None},&(),&(),&mut cells);
                        event=2+m as u32+2*u as u32;
                    }
                }
            }
        } else {
            cells=stock(cells,events,&trace).unwrap().cells;
        }
        (trace.into_inner(),cells.iter().map(|c|c.refused.is_some() as u8).collect())
    }
}

fn main(){
    use std::hint::black_box;
    let s="α\tHello\n\"world\"☃\u{1f}";
    measure("literal",5000,&||original::quote(black_box(s)),&||{
        let mut buf=vec![0;128];
        let n=gallery::cli_gallery_literal(black_box(s.as_bytes()),&mut buf).unwrap();
        buf.truncate(n.try_into().unwrap());
        String::from_utf8(buf).unwrap()
    });
    let reply=b"src\0line\0*\0path\0".repeat(4);
    measure("git reply",5000,&||original::git(black_box(&reply)),
            &||gallery::cli_gallery_ignored(black_box(&reply)).unwrap());
    let a=Path::new("/a/b/target/g");
    let b=Path::new("/a/b/apps/x/app.forma");
    measure("relative",2000,&||original::path(black_box(a),black_box(b)),
            &||relative(black_box(a),black_box(b)));
    let events=[4,1,2,1];
    measure("compile script",2000,&||retry::run(false,black_box(&events)),
            &||retry::run(true,black_box(&events)));
}
