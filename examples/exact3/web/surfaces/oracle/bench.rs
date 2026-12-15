include!("abi/surfaces.rs");
use std::{hint::black_box,time::Instant};
const HTML:&str=r#"<div data-exact-island="exact-island/a">Safe</div>"#;
fn sample(k:bool)->(u128,u64) {
    let now=Instant::now();
    let mut check=0;
    for _ in 0..100000 {
        let id=black_box("s1");
        let html=black_box(HTML);
        let bytes=if k {
            let mut buf=vec![0;id.len()+html.len()+40];
            let n=web_emit_deferred_slot_template(id.as_bytes(),html.as_bytes(),&mut buf).unwrap();
            assert_eq!(n as usize,buf.len());
            buf
        }else{emit_deferred_slot_template(id,html).unwrap().into_bytes()};
        check+=black_box(bytes).iter().map(|b|*b as u64).sum::<u64>();
    }
    (now.elapsed().as_nanos(),check)
}
fn main(){
    let mut expected=None;
    for i in 0..8 {
        let mut ns=[0;2];
        for j in 0..2 {
            let idx=(i+j)%2;
            let (t,result)=sample(idx==1);
            assert_eq!(*expected.get_or_insert(result),result);
            ns[idx]=t;
        }
        if i>0 {println!("{} {}",ns[0],ns[1]);}
    }
}
