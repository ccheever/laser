use exact_game_android::FrameReading;
use std::{
    cell::RefCell,
    panic::{catch_unwind, AssertUnwindSafe},
    rc::Rc,
};
mod k {
    include!(env!("GA_API"));
}
mod stock {
    use super::*;
    include!(env!("GA_RING"));
    pub fn full() -> Readings {
        let r = Readings::new(2);
        for index in 0..2 {
            r.push(FrameReading {
                index,
                ..Default::default()
            });
        }
        r.0.borrow_mut().written = u64::MAX;
        #[cfg(debug_assertions)]
        {
            r.0.borrow_mut().writes = u64::MAX;
        }
        r
    }
}
mod mixed {
    use super::*;
    include!(env!("GA_SHIM_RING"));
    pub fn full() -> Readings {
        let r = Readings::new(2);
        for index in 0..2 {
            r.push(FrameReading {
                index,
                ..Default::default()
            });
        }
        r.0.borrow_mut().history.written = u64::MAX;
        r
    }
}
fn main() {
    let a = stock::full();
    let b = mixed::full();
    std::panic::set_hook(Box::new(|_| {}));
    let item = FrameReading {
        index: 77,
        ..Default::default()
    };
    let x = catch_unwind(AssertUnwindSafe(|| a.push(item)));
    let y = catch_unwind(AssertUnwindSafe(|| b.push(item)));
    drop(std::panic::take_hook());
    assert_eq!(x.is_err(), y.is_err());
    assert_eq!(a.counts(), b.counts());
    assert_eq!(a.kept(), b.kept());
    #[cfg(debug_assertions)]
    assert_eq!(a.writes(), b.writes());
    println!(
        "panic={} counts={:?} kept={:?}",
        x.is_err(),
        a.counts(),
        a.kept().iter().map(|f| f.index).collect::<Vec<_>>()
    );
}
