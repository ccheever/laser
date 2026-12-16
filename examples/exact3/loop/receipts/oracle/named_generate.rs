#![allow(dead_code,unused_imports)]
use std::collections::BTreeMap;
include!("abi/receipts.rs");
include!("named_ref.rs");

struct Units { units:Vec<usize>, fallback:bool }
impl Units {
    fn reads(&self,_:&usize,_:&str,_:Option<()>) -> Option<()> {self.fallback.then_some(())}
}
struct Fixture {
    entries:BTreeMap<String,[String;6]>,
    values: Vec<[Option<String>;2]>,
}
impl Fixture {
    fn reading(&self,_:&Units,unit:&usize,path:&str,pair:&[String],_:&impl Fn(&str)->bool)->Option<String> {
        let base=std::ptr::eq(&self.entries[path][4],&pair[0]);
        self.values[*unit][base as usize].clone()
    }
}

fn main() {
    let mut seed=0xa14f2951u32;
    let mut pick=|n:usize| {
        seed^=seed<<13; seed^=seed>>17; seed^=seed<<5;
        seed as usize%n
    };
    let paths=["Cargo.lock","Cargo.toml",SETTINGS,"copied/.toml","copied/a/b.toml","copied/🦀.toml","Cargo.lock\0","x","","copied/.TOML"];
    let fields=["","a","b","ab","\0","\r\n","🦀","absent","644","755"];
    let mut count=0;
    for i in 0..1_000_000 {
        let width=if i%4096==0 { [63,64,65][pick(3)] } else {pick(5)};
        let path=paths[pick(paths.len())].to_owned();
        let mut e:[String;6]=std::array::from_fn(|_|fields[pick(fields.len())].into());
        if i%4==0 {e[4]=e[0].clone();}
        if i%3==0 {e[5]=e[1].clone();}
        let units=Units { units:(0..width).collect(), fallback:false };
        let input=Fixture {
            entries:[(path.clone(),e.clone())].into(),
            values:(0..width).map(|_|std::array::from_fn(|_| (pick(3)!=0).then(||fields[pick(fields.len())].to_owned()))).collect(),
        };
        let expected=input.changed_readers(&units);
        let mut catalog=vec![0;5+28*width];
        catalog[0]=width as u64;
        for j in 0..width {catalog[5+j*28+16]=u64::MAX;}
        let mut text=Vec::new();
        let mut put=|s:&str| {
            let w=(text.len() as u64)<<32 | s.len() as u64;
            text.extend_from_slice(s.as_bytes());
            w
        };
        let mut row=vec![put(&path),put(&e[0]),put(&e[1]),put(&e[4]),put(&e[5])];
        for pair in &input.values {
            for s in pair {row.push(s.as_deref().map_or(u64::MAX,&mut put));}
        }
        let mut action=[9];
        let plan=ffi::lo_receipts_plan(&catalog,&[],&row[..5],&text,&mut action).unwrap();
        assert_eq!(plan,((expected.len() as u64)<<32)|width as u64,"{i} {path:?} {e:?}");
        assert_eq!(action[0],if expected.is_empty(){0}else if e[..2]==e[4..]{1}else{2},"{i} {path:?} {e:?}");
        let mut flags=vec![0;width];
        let mut map=[0;5];
        let len=ffi::lo_receipts_changed_readers(&catalog,&row,&text,&mut flags,&mut map).unwrap();
        assert!(len<=5,"{i} {path:?} {e:?}");
        let mut q=vec![9;width+1];
        assert_eq!(ffi::lo_receipts_choose(&map[..len as usize],&text,&row[..1],&text,width as u32,&mut q).unwrap(),q.len() as u64,"{i} {path:?} {e:?}");
        assert_eq!(q[0],widen(Some(&expected),&&path) as u8,"{i} {path:?} {e:?} {:?}",input.values);
        for j in 0..width {
            let answer=if expected.is_empty(){0}else if units.selected(Some(&expected),&path,j,&j){1}else{2};
            assert_eq!(q[j+1],answer,"{i} {path:?} {e:?} {:?}",input.values);
        }
        count+=1;
    }
    println!("{{\"plan\":{count},\"changed_readers\":{count},\"choose\":{count}}}");
}
