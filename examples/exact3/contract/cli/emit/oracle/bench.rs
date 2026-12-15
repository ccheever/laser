use std::{hint::black_box, time::Instant};
#[path="adapter/view.rs"] mod view;
mod k {include!(env!("EMIT_BINDINGS"));}
fn elapsed(mut f: impl FnMut()) -> u128 {
    let start=Instant::now();
    for _ in 0..100 { f(); }
    start.elapsed().as_nanos()/100
}
fn main(){
    let tests = include_str!(concat!(env!("RUST_TREE"), "/contract/cli/tests/it/rust_shapes.rs"));
    let src=tests.split("r#\"").nth(1).unwrap().split("\"#;").next().unwrap();
    let p=contract::compile(src).unwrap();
    let names=Default::default();
    let expected=contract::rust(&p,&names).unwrap();
    let rows=view::view(&p,&[],None);
    let render=|b:&[u8]|{
        let mut dst=vec![0;expected.len()+1];
        let n=k::cli_rust(b,&mut dst).unwrap();
        assert_eq!(n,dst.len() as i64);
        assert_eq!(dst[0],0);
        dst.remove(0);
        String::from_utf8(dst).unwrap()
    };
    let stock=||{assert_eq!(contract::rust(black_box(&p),&names).unwrap(),expected);};
    let section=||{assert_eq!(render(black_box(&rows)),expected);};
    let full=||{
        black_box(&p).redecode().unwrap();
        assert_eq!(render(&view::view(&p,&[],None)),expected);
    };
    stock();section();full();
    println!("pair,rust_ns,k_integrated_ns,rust_repeat_ns,k_section_ns,input_bytes,output_bytes");
    for i in 0..15 {
        let (r,k)=if i%2==0 {(elapsed(stock),elapsed(full))} else {let k=elapsed(full);(elapsed(stock),k)};
        println!("{i},{r},{k},{},{},{},{}",elapsed(stock),elapsed(section),rows.len(),expected.len()+1);
    }
}
