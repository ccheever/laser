use std::{hint::black_box,time::Instant};
pub fn bench(){
    let s=super::feeds().remove(3);
    let f=contract_syntax::parse(&s).unwrap();
    let ck=contract_types::check(&f,|_|false).unwrap();
    let doc=super::Doc::expanded(&f,&ck.expanded);
    let n=doc.data.len();
    eprintln!("page-clock bytes {n}");
    for round in 0..9 {
        for which in [round%2,1-round%2] {
            let start=Instant::now();
            for _ in 0..2000 {
                if which==0 {
                    let errors=contract_analyze::check_all(black_box(&ck)).unwrap_err();
                    assert_eq!(errors.len(),1);
                    black_box(errors);
                } else {
                    let mut w=vec![0;n];
                    let mut d=vec![0;512];
                    let count=ca_ffi::ffi::ca_run(2,black_box(&doc.data),&mut w,&mut d).unwrap();
                    assert!(count>0 && count<512);
                    black_box((&d[..count as usize],w));
                }
            }
            println!("{round} {} {}",["Rust","K"][which],start.elapsed().as_nanos());
        }
    }
}
