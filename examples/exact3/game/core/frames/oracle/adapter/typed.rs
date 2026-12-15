// Inputs to the public API include a borrowed, non-scalar Copy payload,
// an empty query, a failed first call, and a noncommutative operation.
use exact_game_core::*;
use std::sync::atomic::{AtomicUsize,Ordering::SeqCst};
#[derive(Clone,Copy,Data)]
struct Element(u32);
#[derive(Clone,Copy,Data)]
struct Empty;
components! { saved: [Element, Empty], }
static CALLS:AtomicUsize=AtomicUsize::new(0);
struct Scene;
impl Game for Scene {
    type Args=();
    fn registration()->Registration { Registration::new().list(list()) }
    fn setup(w:&mut World,_:&()) {
        for x in [9,2,7] { w.spawn(Element(x)); }
    }
    fn tick(_: &mut World,_:&Input,_:&()) {}
    fn present(w:&Read,p:&mut Present,_:&Settings) {
        let local=String::from("first");
        let empty=w.shared_fold(Some(local.as_str()),|_,_:&Empty|panic!("empty"));
        let read=w.shared_fold((local.as_str(),0u64),|(name,total),e:&Element|{
            if CALLS.fetch_add(1,SeqCst)==1 { panic!("failed row"); }
            (name,10*total+u64::from(e.0))
        });
        p.global(|_| {
            let err=std::panic::catch_unwind(std::panic::AssertUnwindSafe(&read)).unwrap_err();
            let text=err.downcast_ref::<&str>().unwrap();
            println!("{text}: {}",CALLS.load(SeqCst));
        });
        for _ in 0..2 {
            p.global(|_| {
                let (tag,value)=read();
                println!("{tag} {value} {:?} {}",empty(),CALLS.load(SeqCst));
            });
        }
        p.global(|_| {
            let again=std::cell::Cell::<Option<&dyn Fn()>>::new(None);
            // A temporary cycle borrows the fold through the one-shot
            // callback. Neither implementation has drop glue for this T.
            fn plain<T>(v:T)->std::mem::ManuallyDrop<T> {
                assert!(!std::mem::needs_drop::<T>());
                std::mem::ManuallyDrop::new(v)
            }
            let visit=plain(w.shared_fold((&again,0u32),|(next,total),e:&Element|{
                if let Some(callback)=next.take() { callback(); }
                (next,total+e.0)
            }));
            let nested=||println!("nested {}",visit().1);
            again.set(Some(&nested));
            let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||visit().1));
            let err=result.unwrap_err();
            let text=err.downcast_ref::<&str>().copied()
                .or_else(||err.downcast_ref::<String>().map(String::as_str)).unwrap();
            println!("outer {text} cached {}",visit().1);
        });
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_|{}));
    let mut sim=Sim::new::<Scene>((),1,Identity::default()).unwrap();
    sim.present(&Settings::default());
}
