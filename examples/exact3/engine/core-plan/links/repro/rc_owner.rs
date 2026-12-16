// Standalone host experiment for the shared Rc conversion (source 1).
// Compile alongside the generated K bindings. This uses the std runner.
#![allow(dead_code, unused_imports)]
#[path = "plans/holder.rs"]
mod holder;
#[path = "abi/production.rs"]
mod links;
use holder::host::Session;
use links::ffi::cp_links_into_plan;
use std::rc::Rc;

fn main() {
    let mut t = Session::new(1).unwrap();
    t.create(0).unwrap();
    let mut seen = 0;
    for j in 0..65536 {
        let payload = t.reserve(0).unwrap();
        let h = t
            .take(0, cp_links_into_plan(0, false).unwrap(), 0, payload)
            .unwrap();
        let mut model = Rc::new(j);
        let external = model.clone();
        let weak = Rc::downgrade(&external);
        let h2 = t
            .take(0, cp_links_into_plan(1, true).unwrap(), h, 0)
            .unwrap();
        assert!(t.retain(0, h2, false, true).unwrap());
        assert_eq!(h, h2);
        assert_eq!(t.strong(0, h).unwrap(), Rc::strong_count(&model) as u64);
        let mut dropped = [0];
        let mut extra = Vec::new();
        for _ in 0..((j >> 1) % 13) {
            extra.push(model.clone());
            assert!(t.retain(0, h, false, false).unwrap());
        }
        let mut observers = Vec::new();
        for _ in 0..((j >> 5) % 7) {
            observers.push(weak.clone());
            assert!(t.retain(0, h, true, true).unwrap());
        }
        assert_eq!(t.strong(0, h).unwrap(), Rc::strong_count(&model) as u64);
        let move_only = j % 2 == 0;
        if move_only {
            for owner in extra.drain(..) {
                drop(owner);
                assert!(t.release(0, h, false, &mut dropped).unwrap() && dropped == [0]);
            }
        }
        let other = if move_only {
            drop(external);
            assert!(t.release(0, h2, false, &mut dropped).unwrap());
            assert_eq!(dropped, [0]);
            None
        } else {
            Some(external)
        };
        let action = t.request(0, h).unwrap();
        assert_eq!(action, if move_only { 3 } else { 2 });
        let clone = if move_only { 0 } else { t.reserve(0).unwrap() };
        let next = t.answer(0, h, action, clone).unwrap();
        assert!(next != h && next > 0);
        *Rc::make_mut(&mut model) += 1;
        assert_eq!(
            t.retain(0, h, true, false).unwrap(),
            weak.upgrade().is_some()
        );
        if other.is_some() {
            assert!(t.release(0, h, false, &mut dropped).unwrap() && dropped == [0]);
            assert_eq!(t.payload(0, h).unwrap(), payload);
            for owner in extra.drain(..) {
                drop(owner);
                assert!(t.release(0, h, false, &mut dropped).unwrap() && dropped == [0]);
            }
            drop(other);
            assert!(t.release(0, h, false, &mut dropped).unwrap() && dropped == [payload]);
            assert!(t.recycle(0, payload).unwrap());
        }
        assert!(!t.retain(0, h, true, false).unwrap() && weak.upgrade().is_none());
        for observer in observers {
            assert_eq!(
                t.retain(0, h, true, false).unwrap(),
                observer.upgrade().is_some()
            );
            assert!(t.release(0, h, true, &mut dropped).unwrap() && dropped == [0]);
        }
        assert!(t.release(0, h, true, &mut dropped).unwrap() && dropped == [0]);
        assert!(t.release(0, next, false, &mut dropped).unwrap());
        assert_eq!(dropped, [if move_only { payload } else { clone }]);
        assert!(t.recycle(0, dropped[0]).unwrap());
        seen += 1;
    }
    println!("{seen} Rc histories");
}
