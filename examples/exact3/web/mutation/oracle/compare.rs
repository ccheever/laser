include!("stock.rs");
mod k {
    include!(env!("BINDINGS"));
}
use std::hint::black_box;
use std::time::Instant;

fn emit(laser: bool, keyed: u8, rows: &[String], stand: &str) -> String {
    if !laser {
        return if keyed == 1 {keyed_gate(rows)} else {resource_gate(rows,stand)};
    }
    let gate = rows.first().map_or("",String::as_str);
    let mount = rows.get(1).map_or("",String::as_str);
    let mut dst = vec![0; 128+gate.len()+mount.len()+stand.len()];
    let n = k::web_mutation_gate(keyed,rows.len() as u32,gate.as_bytes(),mount.as_bytes(),stand.as_bytes(),&mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}

fn main() {
    let rows = vec![String::from("s0&&s1"),String::from("s0")];
    let batch = |laser| {
        let start = Instant::now();
        let mut capacity = 0;
        for i in 0..100000 {
            let s = emit(laser, (i%2) as u8,black_box(&rows[..(i/2)%3]),black_box("\"\""));
            capacity+=black_box(s).capacity();
        }
        (start.elapsed().as_nanos(),capacity)
    };
    if let Some(side) = std::env::args().nth(1) {
        black_box(batch(side == "k"));
        return;
    }
    for k in 0..=1 {
        for n in 0..=2 {
            assert_eq!(emit(true,k,&rows[..n],"\"\""),emit(false,k,&rows[..n],"\"\""));
        }
    }
    for i in 0..7 {
        let (r,k)=if i%2==0 {(batch(false),batch(true))} else {let k=batch(true);(batch(false),k)};
        println!("{} {} {} {} {}",r.0,k.0,batch(false).0,r.1,k.1);
    }
}
