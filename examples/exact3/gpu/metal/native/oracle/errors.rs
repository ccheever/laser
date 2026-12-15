// Compile the original classifier unchanged. Observe every Foundation
// query at its depth, including rejected downcasts and iterator exhaustion.
#![allow(non_snake_case, non_upper_case_globals, unused_unsafe)]
use std::{any::Any, cell::RefCell, rc::Rc};
type Object = Rc<dyn Any>;
thread_local! {static TRACE: RefCell<Vec<(usize,u8,u64)>> = const {RefCell::new(Vec::new())};}
fn record(depth: usize, request: u8, value: u64) {
    TRACE.with_borrow_mut(|log| log.push((depth, request, value)));
}
mod objc2_foundation {
    use super::*;
    pub const NSPOSIXErrorDomain: u64 = 1;
    pub const NSCocoaErrorDomain: u64 = 2;
    pub const NSUnderlyingErrorKey: u8 = 5;
    pub const NSMultipleUnderlyingErrorsKey: u8 = 6;
    pub struct NSArray(pub usize, pub Vec<Object>);
    impl NSArray {
        pub fn iter(&self) -> impl Iterator<Item = Object> + '_ {
            let mut objects = self.1.iter();
            std::iter::from_fn(move || {
                let obj = objects.next();
                record(
                    self.0,
                    7,
                    obj.map_or(0, |o| 1 + u64::from(o.is::<NSError>())),
                );
                obj.cloned()
            })
        }
    }
}
struct Domain(u64);
impl Domain {
    fn isEqualToString(&self, name: u64) -> bool {
        self.0 == name
    }
}
struct NSError {
    depth: usize,
    domain: u64,
    code: isize,
    single: Option<Object>,
    multiple: Option<Object>,
}
impl NSError {
    fn domain(&self) -> Domain {
        let first = TRACE.with_borrow(|log| log.is_empty());
        record(self.depth, if first { 0 } else { 2 }, self.domain);
        Domain(self.domain)
    }
    fn code(&self) -> isize {
        let first = TRACE.with_borrow(|log| log.len() == 1);
        record(
            self.depth,
            if first {
                1
            } else if self.domain == 1 {
                3
            } else {
                4
            },
            self.code as u64,
        );
        self.code
    }
    fn userInfo(&self) -> &Self {
        self
    }
    fn objectForKey(&self, key: u8) -> Option<Object> {
        let item = if key == 5 {
            &self.single
        } else {
            &self.multiple
        };
        if self.depth >= 8 {
            record(self.depth, key + 3, u64::from(item.is_some()));
        } else {
            let valid = item.as_ref().is_some_and(|o| {
                if key == 5 {
                    o.is::<NSError>()
                } else {
                    o.is::<objc2_foundation::NSArray>()
                }
            });
            record(self.depth, key, u64::from(valid));
        }
        item.clone()
    }
}
#[path = "reference_errors.rs"]
mod reference;
fn node(depth: usize, domain: u64, code: isize) -> NSError {
    NSError {
        depth,
        domain,
        code,
        single: None,
        multiple: None,
    }
}
fn trace(error: NSError) {
    let discard = reference::consumed_payload_refusal(&error);
    print!("error {}", u8::from(discard));
    TRACE.with_borrow_mut(|log| {
        for (d, r, n) in log.drain(..) {
            print!(" {d} {r} {n}");
        }
    });
    println!();
}
fn wrap(depth: usize, mut e: NSError, lists: bool) -> NSError {
    for d in (0..depth).rev() {
        let mut outer = node(d, 2, 4);
        if lists && d % 2 == 0 {
            outer.multiple = Some(Rc::new(objc2_foundation::NSArray(
                d,
                vec![Rc::new(()), Rc::new(e)],
            )));
        } else {
            outer.single = Some(Rc::new(e));
        }
        e = outer;
    }
    e
}
fn main() {
    for domain in 0..=2 {
        for code in [
            isize::MIN,
            -1,
            0,
            1,
            2,
            3,
            4,
            5,
            28,
            511,
            512,
            640,
            767,
            768,
            999,
            isize::MAX,
        ] {
            trace(node(0, domain, code));
            trace(wrap(1, node(1, domain, code), false));
            let mut root = node(0, 2, 4);
            root.single = Some(Rc::new(node(1, 1, 2)));
            root.multiple = Some(Rc::new(objc2_foundation::NSArray(
                0,
                vec![
                    Rc::new(node(1, 0, 512)),
                    Rc::new(()),
                    Rc::new(node(1, domain, code)),
                    Rc::new(node(1, 2, 4)),
                ],
            )));
            trace(root);
        }
    }
    for depth in 0..=10 {
        for lists in [false, true] {
            trace(wrap(depth, node(depth, 1, 28), lists));
            for kind in 0..=4 {
                let mut e = node(depth, 2, 4);
                match kind {
                    1 => e.single = Some(Rc::new(())),
                    2 => e.multiple = Some(Rc::new(())),
                    3 => e.multiple = Some(Rc::new(objc2_foundation::NSArray(depth, vec![]))),
                    4 => {
                        e.single = Some(Rc::new(node(depth + 1, 1, 28)));
                        e.multiple = Some(Rc::new(()));
                    }
                    _ => (),
                }
                trace(wrap(depth, e, lists));
            }
        }
    }
}
