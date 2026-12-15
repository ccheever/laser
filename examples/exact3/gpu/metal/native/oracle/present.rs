// Observe callback registration independently of the method's name.
// The unmodified presentation functions run with SDK-shaped doubles.
#![allow(non_snake_case, non_upper_case_globals, unused_unsafe)]
use std::{
    cell::Cell,
    ptr::NonNull,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
thread_local! {
    static ADD:Cell<u8>=const { Cell::new(2) };
    static SESSION:Cell<(bool,bool,u8)>=const { Cell::new((false,false,0)) };
    static READ:Cell<bool>=const { Cell::new(false) };
}
struct ProtocolObject<T: ?Sized>(T);
impl<T: ?Sized> std::ops::Deref for ProtocolObject<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
struct MTLCommandBufferStatus;
impl MTLCommandBufferStatus {
    const Completed: u64 = 4;
}
type Cmd = ProtocolObject<dyn MTLCommandBuffer>;
type Drawable = ProtocolObject<dyn MTLDrawable>;
mod block2 {
    use std::rc::Rc;
    pub struct RcBlock<F: ?Sized>(Rc<F>);
    impl<A: 'static> RcBlock<dyn Fn(A)> {
        pub fn new(f: impl Fn(A) + 'static) -> Self {
            Self(Rc::new(f))
        }
        pub fn as_ptr(block: &Self) -> *const dyn Fn(A) {
            Rc::as_ptr(&block.0)
        }
    }
    impl<F: ?Sized> std::ops::Deref for RcBlock<F> {
        type Target = F;
        fn deref(&self) -> &F {
            &self.0
        }
    }
}
macro_rules! selector {
    (addPresentedHandler:) => {
        ()
    };
}
mod objc2 {
    pub(crate) use selector as sel;
    pub mod runtime {
        pub trait NSObjectProtocol {
            fn respondsToSelector(&self, _: ()) -> bool;
        }
    }
}
impl objc2::runtime::NSObjectProtocol for Drawable {
    fn respondsToSelector(&self, _: ()) -> bool {
        self.supported()
    }
}
trait MTLCommandBuffer {
    fn addCompletedHandler(&self, _: *const dyn Fn(NonNull<Cmd>)) {
        ADD.set(1)
    }
    fn status(&self) -> u64;
}
impl MTLCommandBuffer for u64 {
    fn status(&self) -> u64 {
        *self
    }
}
trait MTLDrawable {
    fn addPresentedHandler(&self, _: *const dyn Fn(NonNull<Drawable>)) {
        ADD.set(0)
    }
    fn supported(&self) -> bool;
}
impl MTLDrawable for bool {
    fn supported(&self) -> bool {
        *self
    }
}
fn presented_handler(
    _: impl Fn(Result<(usize, f64), String>) + Send + Sync + 'static,
) -> block2::RcBlock<dyn Fn(NonNull<Drawable>)> {
    block2::RcBlock::new(|_| unreachable!())
}
mod window {
    pub struct Session {
        pub present: bool,
        pub on_console: bool,
        pub asleep: bool,
    }
}
mod objc2_core_foundation {
    pub struct CFString;
    impl CFString {
        pub fn from_static_str(s: &str) -> Box<Self> {
            assert_eq!(s, "kCGSSessionOnConsoleKey");
            Box::new(Self)
        }
    }
    pub struct CFType(pub Option<CFBoolean>);
    pub struct CFBoolean(pub bool);
    impl CFBoolean {
        pub fn as_bool(&self) -> bool {
            self.0
        }
    }
    impl CFType {
        pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
            (self.0.as_ref()? as &dyn std::any::Any).downcast_ref()
        }
    }
}
mod objc2_core_graphics {
    use super::{READ, SESSION, objc2_core_foundation::*};
    pub fn CGMainDisplayID() -> u32 {
        1
    }
    pub fn CGDisplayIsAsleep(_: u32) -> bool {
        SESSION.get().1
    }
    pub fn CGSessionCopyCurrentDictionary() -> Option<Dict> {
        let (present, _, key) = SESSION.get();
        present.then(|| {
            Dict(match key {
                0 => None,
                3 => Some(CFType(None)),
                _ => Some(CFType(Some(CFBoolean(key == 2)))),
            })
        })
    }
    pub struct Dict(Option<CFType>);
    impl Dict {
        pub fn value(&self, _: *const std::ffi::c_void) -> *const std::ffi::c_void {
            assert!(!READ.replace(true));
            self.0
                .as_ref()
                .map_or(std::ptr::null(), |x| std::ptr::from_ref(x).cast())
        }
    }
}
#[path = "reference_present.rs"]
mod reference;
fn main() {
    for selector in [false, true] {
        let drawable = &ProtocolObject(selector) as &Drawable;
        for record in [false, true] {
            ADD.set(2);
            let called = Arc::new(AtomicBool::default());
            if record {
                let flag = called.clone();
                reference::record_presented(drawable, move |result| {
                    assert_eq!(result.unwrap_err(), "drawable has no presented handler");
                    assert!(!flag.swap(true, Ordering::SeqCst));
                });
            } else {
                reference::on_presented(&ProtocolObject(0u64), drawable, called.clone());
            }
            assert_eq!(called.load(Ordering::SeqCst), ADD.get() == 2);
            println!("handler {} {} {}", selector as u8, record as u8, ADD.get());
        }
    }
    for status in [0, 1, 2, 3, 4, 5, 6, u64::MAX] {
        let flag = Arc::new(AtomicBool::default());
        let cmd = &ProtocolObject(status) as &Cmd;
        reference::presenting_completion(flag.clone())(NonNull::from(cmd));
        println!(
            "presented {status} {} {}",
            MTLCommandBufferStatus::Completed,
            flag.load(Ordering::Acquire) as u8
        );
    }
    for present in [false, true] {
        for asleep in [false, true] {
            for key in 0..=3 {
                SESSION.set((present, asleep, key));
                READ.set(false);
                let out = reference::session_state().map_or_else(
                    |msg| {
                        assert!(msg.contains("absent or not a boolean"));
                        8
                    },
                    |s| u8::from(s.present) + 2 * u8::from(s.on_console) + 4 * u8::from(s.asleep),
                );
                println!(
                    "session {} {} {} {} {out}",
                    present as u8,
                    asleep as u8,
                    key % 3,
                    READ.get() as u8
                );
            }
        }
    }
}
