use std::{hint::black_box,io::{BufRead, Cursor},time::Instant};
include!("reference.rs");
mod fs_ffi { include!("abi/server.rs"); }
mod adapted {
    use std::io::BufRead;
    include!("line.rs");
    pub fn next(c: &mut impl BufRead) -> Vec<u8> {
        read_line(c, 1<<20).unwrap().unwrap().unwrap()
    }
}

fn time(src: &[u8], k: bool) -> u128 {
    let start=Instant::now();
    for _ in 0..20000 {
        let mut c=Cursor::new(black_box(src));
        let v=if k {adapted::next(&mut c)} else {read_line(&mut c,1<<20).unwrap().unwrap().unwrap()};
        assert_eq!(black_box(&v[..]), &src[..src.len()-1]);
        assert_eq!(c.position(), src.len() as u64);
    }
    start.elapsed().as_nanos()
}

fn main() {
    let src=format!(r##"{{"method":"transaction","client":"editor","ops":[{{"op":"set-token","name":"base","value":"#203040"}}]}}"##);
    let bytes=format!("{src}\n").into_bytes();
    let mut c=Cursor::new(&bytes);
    let r=read_line(&mut c,1<<20).unwrap().unwrap().unwrap();
    let k=adapted::next(&mut Cursor::new(&bytes));
    println!("payload {}, retained capacities rust {} k {}, K state 12 bytes",r.len(),r.capacity(),k.capacity());
    for i in 0..12 {
        let a=time(&bytes,i%2==1);
        let b=time(&bytes,i%2==0);
        let noise=time(&bytes,false);
        let (r,k)=if i%2==0 {(a,b)} else {(b,a)};
        println!("{i},{r},{k},{noise}");
    }
}
