use std::hint::black_box;
use std::time::Instant;
include!("abi/windows.rs");
struct Stack(u32);
impl Stack {
    fn pop(&mut self) -> Option<u32> { Some(self.0) }
}
struct Mounts { retired:Stack }
impl Mounts {
    fn next(&mut self)->u32 {include!("step.rs")}
}
fn main() {
    let native = std::env::args().nth(1).unwrap()=="rust";
    let start=Instant::now();
    let mut sum=0u64;
    for i in 0..1_000_000u32 {
        let v=black_box(i.wrapping_sub(1));
        let next = if native { Mounts{retired:Stack(v)}.next() } else {cp_windows_next(v).unwrap()};
        sum+=u64::from(black_box(next));
    }
    println!("{} {}",start.elapsed().as_nanos(),sum);
}
