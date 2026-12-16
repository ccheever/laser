use std::panic::{catch_unwind,AssertUnwindSafe};
fn reference(tick:&mut u32) {
    // PINNED
}
fn observe(f:fn(&mut u32),start:u32)->(bool,u32) {
    let mut n=start;
    let ok=catch_unwind(AssertUnwindSafe(|| f(&mut n))).is_ok();
    (ok,n)
}
fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    for n in [0,1,u32::MAX-1,u32::MAX]{
        assert_eq!(observe(advance,n),observe(reference,n),"tick {n}");
    }
    let (ok,n)=observe(advance,u32::MAX);
    println!("debug={} overflow={} state={n}",cfg!(debug_assertions),!ok);
}
