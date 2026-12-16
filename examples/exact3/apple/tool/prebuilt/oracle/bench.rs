use std::{hint::black_box, time::Instant};
mod k { include!("abi/prebuilt.rs"); }
    type Result<T> = std::result::Result<T, String>;
    include!("validate.rs");
fn measured(which: u8, input: &str) -> u128 {
    let start = Instant::now();
    for _ in 0..100000 {
        let mut dst = [0u8;40];
        let x = black_box(input);
        match which {
            0 => {
                if x.len() != 40 || !x.bytes().all(|b| b.is_ascii_hexdigit()) { panic!() }
                for (d,b) in dst.iter_mut().zip(x.bytes()) { *d = b.to_ascii_lowercase() }
            }
            1 => assert_eq!(k::at_prebuilt_commit(x.as_bytes(), &mut dst).unwrap(),40),
            _ => dst.copy_from_slice(validate_commit(x).unwrap().as_bytes()),
        }
        black_box(dst);
    }
    start.elapsed().as_nanos()
}
fn main(){
    let input = "0123456789ABCDEFabcdef0123456789abcdef00";
    for i in 0..13 {
        let mut sample = [0u128;4];
        for j in 0..4 {
            let slot = if i%2==0 {j} else {3-j};
            sample[slot] = measured([0,1,2,0][slot], input);
        }
        if i>0 {println!("{sample:?}")}
    }
}
