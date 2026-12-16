// The reference takes this method verbatim from Work in the Rust pin.
mod inventory;
#[derive(Default)]
struct Counts { bytes_hashed:u64 }
#[derive(Default)]
struct Work { counts:std::cell::RefCell<Counts> }
impl Work {
@ADD@
}

fn main() {
    std::panic::set_hook(Box::new(|_|{}));
    let checked=std::panic::catch_unwind(||std::hint::black_box(u64::MAX)+1).is_err();
    let mut w=[0;12];
    let mut trials=0;
    for old in [0u64,1,u64::MAX-1,u64::MAX] {
        for amount in [0u64,1,2,u64::MAX] {
            let reference=Work::default();
            reference.counts.borrow_mut().bytes_hashed=old;
            let ok=std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                ||reference.add(|c|c.bytes_hashed+=amount))).is_ok();
            w[1]=old;
            let actual=inventory::lo_inventory_tally(&mut w,1,amount,cfg!(debug_assertions),checked).unwrap();
            assert_eq!(ok,actual);
            assert_eq!(w[1],reference.counts.borrow().bytes_hashed);
            trials+=1;
        }
    }
    println!("{} {} {trials}",cfg!(debug_assertions),checked);
}
