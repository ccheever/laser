use contract_syntax::{parse, CollectionForm};
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let samples: Vec<_> = CollectionForm::ALL.iter().map(|f| {
        parse(f.example()).unwrap().collections()[0].clone()
    }).collect();
    let rust = |c: &contract_syntax::CollectionDecl| c.forms().into_iter().map(|x| x as u8).collect::<Vec<_>>();
    let k = |c: &contract_syntax::CollectionDecl| {
        let mut output = vec![0; CollectionForm::ALL.len()];
        let n = syntax_ffi::cs_collection_decl_forms(
            if c.second_key.is_some() {0} else {u32::MAX},
            c.order_served, c.field_paths.len().try_into().unwrap(),
            if c.partition.is_some() {0} else {u32::MAX}, &mut output).unwrap();
        assert!(n as usize <= output.len());
        output.truncate(n as usize);
        output
    };
    for c in &samples {
        assert_eq!(rust(c),k(c));
    }
    let measure = |via_k:bool| {
        let now = Instant::now();
        for _ in 0..100_000 {
            for c in black_box(&samples) {
                black_box(if via_k { k(black_box(c)) } else { rust(black_box(c)) });
            }
        }
        now.elapsed().as_nanos()
    };
    if let Some(mode) = std::env::args().nth(1) {
        println!("{mode} {} ns", measure(mode == "k"));
        return;
    }
    println!("collection forms,{} calls per sample",samples.len()*100_000);
    println!("pair,rust_ns,k_ns");
    for i in 0..7 {
        let a = measure(i%2==1);
        let b = measure(i%2==0);
        let (r,k) = if i%2==0 {(a,b)} else {(b,a)};
        println!("{i},{r},{k}");
    }
}
