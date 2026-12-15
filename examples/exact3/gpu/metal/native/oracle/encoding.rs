// Only the Metal protocol object, retain and exception primitive are
// substituted. EncoderScope, Encoding, Drop and recovery are original Rust.
#![allow(non_snake_case)]
use std::{cell::Cell, rc::Rc};
struct ProtocolObject<T: ?Sized>(T);
type Obj<T> = Rc<ProtocolObject<T>>;
trait MTLCommandBuffer {}
impl MTLCommandBuffer for () {}
trait MTLCommandEncoder {
    fn endEncoding(&self);
}
impl<T: MTLCommandEncoder + ?Sized> MTLCommandEncoder for ProtocolObject<T> {
    fn endEncoding(&self) {
        self.0.endEncoding()
    }
}
struct Retain<E: ?Sized>(Obj<E>);
impl<E: ?Sized> MTLCommandEncoder for Retain<E>
where
    ProtocolObject<E>: MTLCommandEncoder,
{
    fn endEncoding(&self) {
        self.0.endEncoding()
    }
}
impl<E: ?Sized + 'static> ProtocolObject<E>
where
    ProtocolObject<E>: MTLCommandEncoder,
{
    fn from_retained(value: Obj<E>) -> Obj<dyn MTLCommandEncoder> {
        Rc::new(ProtocolObject(Retain(value)))
    }
}
struct Driver {
    attempts: Rc<Cell<u32>>,
    failures: u32,
}
impl MTLCommandEncoder for Driver {
    fn endEncoding(&self) {
        let n = self.attempts.get();
        self.attempts.set(n + 1);
        if self.failures & (1 << n) != 0 {
            panic!("native throw")
        }
    }
}
fn native<T>(label: &str, call: impl FnOnce() -> T) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(call)).map_err(|_| label.to_owned())
}
#[path = "reference_encoding.rs"]
mod reference;
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for explicit in [false, true] {
        for recoveries in 0..=2 {
            for failures in 0..32 {
                let cmd: Obj<dyn MTLCommandBuffer> = Rc::new(ProtocolObject(()));
                let cleanup = reference::Cleanup::default();
                let scope = reference::EncoderScope {
                    cmd: &cmd,
                    cleanup: &cleanup,
                };
                let attempts = Rc::new(Cell::new(0));
                let encoder = Rc::new(ProtocolObject(Driver {
                    attempts: attempts.clone(),
                    failures,
                }));
                let weak = Rc::downgrade(&encoder);
                let entry = scope.open(encoder);
                let thrown = if explicit {
                    native("end", || entry.end()).is_err()
                } else {
                    drop(entry);
                    false
                };
                let mut held = cleanup.take();
                let first = attempts.get();
                let saved = held.is_some();
                assert_eq!(Rc::strong_count(&cmd) > 1, saved);
                assert_eq!(weak.upgrade().is_some(), saved);
                if let Some(pair) = held.as_mut() {
                    for _ in 0..recoveries {
                        let _ = pair.close();
                    }
                }
                let pre_drop = attempts.get();
                drop(held);
                let forgotten = weak.upgrade().is_some();
                assert_eq!(Rc::strong_count(&cmd) > 1, forgotten);
                println!(
                    "encoder {} {recoveries} {failures} {} {first} {} {pre_drop} {} {}",
                    explicit as u8,
                    thrown as u8,
                    saved as u8,
                    attempts.get(),
                    forgotten as u8
                );
            }
        }
    }
}
