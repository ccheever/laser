mod shot;
use shot::ffi as k;

#[derive(Clone, Copy)]
struct Header { base: u64 }
struct Revision { header: Header }
fn main() {
    std::panic::set_hook(Box::new(|_|{}));
    for base in [0,1,u64::MAX-1,u64::MAX] {
        let mut reference=Revision { header:Header {base} };
        let mut candidate=Revision { header:Header {base} };
        let a=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let r=&mut reference;
            STOCK
        }));
        let b=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let r=&mut candidate;
            ADAPTED
        }));
        assert_eq!(a.is_ok(),b.is_ok());
        assert_eq!(candidate.header.base,reference.header.base);
        println!("{} {}",a.is_ok(),candidate.header.base);
    }
}
