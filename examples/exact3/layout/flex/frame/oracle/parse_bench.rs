#[allow(dead_code)]
#[path="share_edges.rs"]
mod edges;
fn main(){
    let mut hash=0u64;
    for _ in 0..80_000{
        let s=std::hint::black_box(edges::moved());
        hash=hash.wrapping_mul(43).wrapping_add(s.len()as u64).wrapping_add(s.as_bytes()[s.len()-1]as u64);
    }
    if std::env::args().nth(1).as_deref()==Some("check"){println!("{hash}");}
    std::hint::black_box(hash);
}
