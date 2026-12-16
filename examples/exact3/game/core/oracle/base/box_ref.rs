use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;
include!("fixture.rs");

fn copied<T: Clone>(src: &Option<T>) -> Option<T> {
    catch_unwind(AssertUnwindSafe(|| src.clone())).unwrap_or(None)
}

fn clear<T>(held: &mut Option<T>) -> u64 {
    let code = if catch_unwind(AssertUnwindSafe(|| drop(held.take()))).is_ok() { 1 } else { 2 };
    assert!(held.is_none());
    drop(held.take());
    code
}

fn fragile(remaining: u32, serial: u32) -> u64 {
    let control = Rc::new(Control::default());
    control.clone.set(remaining);
    control.drop_value.set(Some((7, serial)));
    let mut a = Some(Fragile { value: 7, copy: 0, control: control.clone() });
    let mut b = copied(&a);
    let mut c = copied(if b.is_some() { &b } else { &a });
    let mut result = b.as_ref().map_or(0, |v| v.copy as u64);
    result = result * 10 + c.as_ref().map_or(0, |v| v.copy as u64);
    result = result * 10 + clear(&mut b);
    result = result * 10 + clear(&mut c);
    result = result * 10 + clear(&mut a);
    result = result * 10 + u64::from(control.drop_value.get().is_some());
    result * 10 + u64::from(control.clone.get())
}

fn allocated(at: u32) -> u64 {
    let trace = Rc::new(CleanupTrace::default());
    let mut a = Some(Allocated { allocation: Rc::new(()), trace: trace.clone(), copy: 0 });
    let mut b = copied(&a);
    let mut c = copied(&a);
    let mut result = trace.next.get() as u64;
    for (i, held) in [&mut b, &mut c, &mut a].into_iter().enumerate() {
        trace.panic.set(i as u32 == at);
        result = result * 10 + clear(held);
    }
    for &copy in trace.dropped.borrow().iter() {
        result = result * 10 + copy as u64;
    }
    result
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for n in 0..5 {
        for serial in 0..5 {
            println!("2 {n} {serial} {}", fragile(n, serial));
        }
    }
    for at in 0..4 {
        println!("3 {at} 0 {}", allocated(at));
    }
    assert!(catch_unwind(|| Some(Brittle).clone()).is_err());
    assert!(Option::<Brittle>::None.clone().is_none());
}
