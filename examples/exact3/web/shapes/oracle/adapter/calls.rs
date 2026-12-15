// Each successful dispatch is compared with a Rust vector. The negative
// build returns before entering K and must lose at least one row per op.
mod bridge {
    include!("bridge.rs");
}
fn nums(s:&str)->Vec<u32> {
    s.split(',').filter(|x|!x.is_empty()).map(|x|x.parse().unwrap()).collect()
}
fn bytes(s:&str)->String {
    String::from_utf8((0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()).unwrap()
}
fn main(){
    let mut missed=std::collections::BTreeSet::new();
    let mut ops=std::collections::BTreeSet::new();
    for line in include_str!("vectors.tsv").lines(){
        let row=line.split('\t').collect::<Vec<_>>();
        let op=row[0].parse::<u32>().unwrap();
        let store=bytes(row[3]);
        let ends=nums(row[2]);
        let fields=ends.windows(2).map(|p| &store[p[0] as usize..p[1] as usize]).collect::<Vec<_>>();
        ops.insert(op);
        if bridge::emit(op,&nums(row[1]),&fields)!=bytes(row[4]) {
            missed.insert(op);
        }
    }
    println!("{} {}",ops.len(),missed.len());
    if !missed.is_empty(){std::process::exit(1)}
}
