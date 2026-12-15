use std::hint::black_box;
use std::time::Instant;

fn main() {
    const N:u32=200_000;
    let mut t=[0;44];
    t[0]=6;
    t[11]=7;
    t[29]=5;
    t[33]=9;
    for round in 0..8 {
        let mut ns=[0;2];
        for i in 0..2 {
            let lane=(round+i)%2;
            let start=Instant::now();
            let total=if lane==0 {
                cs_capture::parser::rust_bench(N)
            } else {
                (0..N).map(|_| syntax_ffi::cs_decl_clause(black_box(&t),b"queue",b"queue",false).unwrap()).sum()
            };
            ns[lane]=start.elapsed().as_nanos();
            assert_eq!(total,14*N);
        }
        println!("open-continuation {round} n={N} rust_ns={} k_ns={}",ns[0],ns[1]);
    }
    println!("token bytes Rust={} K={}",4*size_of::<contract_syntax::Token>(),size_of_val(&t));
}
