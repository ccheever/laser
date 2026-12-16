// Compile both collectors with independent overflow and assertion settings.
#![allow(dead_code, unused_macros)]
extern crate alloc;
use exact_text::bidi;
#[macro_use]
#[path="adapter/work.rs"] mod work;
#[path="stock/text/engine/src/items.rs"] mod original;
#[path="adapter/items.rs"] mod items;

fn main() {
    let checked=std::env::args().nth(1).unwrap()=="yes";
    std::panic::set_hook(Box::new(|_| {}));
    let mut count=0;
    for s in ["", "a", "abc", "a\t文", "\t\n\t", "a\u{ad}b", "a🦀\txyz"] {
        for remaining in 0..=s.len()+1 {
            let start=usize::MAX-remaining;
            macro_rules! trace {
                ($m:ident) => {{
                    let mut v=$m::Items::plain("p");
                    let failed=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
                        v.push_text(s,start,usize::MAX))).is_err();
                    v.push_text("q",1,1);
                    (failed,v.text().to_owned(),format!("{:?}",v.items()),v.utf16_offset(v.text().len()))
                }};
            }
            let reference=trace!(original);
            assert_eq!(reference.0,checked && remaining<s.len());
            assert_eq!(reference,trace!(items),"{s:?} {remaining}");
            count+=1;
        }
    }
    println!("{count}");
}
