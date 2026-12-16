// The same bad operations are run once per implementation. The holder
// exposes the projection to the original seed and work methods.
#![allow(dead_code, unused_imports)]
use exact_game_core::Tick;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[cfg(adapter)]
mod gc { include!(env!("LOOKS_ABI")); }
#[cfg(adapter)]
include!("log.rs");
mod publish;
mod observer;
use observer::{Event, Observer};

#[derive(Default)]
struct Looks(Option<publish::Rows>);
impl Looks {
    fn publication_rows(&self) -> Option<&publish::Rows> { self.0.as_ref() }
}

fn message(f:impl FnOnce())->String {
    let value=catch_unwind(AssertUnwindSafe(f)).expect_err("expected a refusal");
    if let Some(s)=value.downcast_ref::<String>() { return s.clone(); }
    value.downcast_ref::<&str>().unwrap().to_string()
}

fn main() {
    std::panic::set_hook(Box::new(|_|{}));
    for since in [u64::MAX - 2, u64::MAX - 1, u64::MAX] {
        let over = || {
            #[cfg(adapter)]
            { cursor_reset(0,0,since) }
            #[cfg(not(adapter))]
            { exact_game_core::Looks::default().starts_over(since) }
        };
        if since == u64::MAX - 2 {
            assert!(!over());
        } else {
            println!("{}",message(|| { over(); }));
        }
    }
    let log = [1,2,3,4,u64::MAX];
    let expire = |bound: u64| {
        #[cfg(adapter)]
        { log_boundary(log.len(), bound, true, |i| log[i]) }
        #[cfg(not(adapter))]
        { log.partition_point(|at| *at + 1 < bound) }
    };
    assert_eq!(expire(5), 3);
    println!("{}",message(|| { expire(6); }));
    for phase in [1.0e20_f32,f32::INFINITY] {
        let text=message(|| {
            #[cfg(adapter)]
            {
                let r=gc::gc_looks_sample_request(8,9,0,2,0,phase,false,0).unwrap();
                if r.action==3 {panic!("attempt to add with overflow");}
            }
            #[cfg(not(adapter))]
            {
                use exact_game_core::{Track,Phase,Curve};
                let t=Track{start:Tick(8),ticks:2,phase:Phase::from_bits(0),
                    curve:Curve::Linear,value:10.0_f32,target:30.0};
                t.at(Tick(9),phase);
            }
        });
        println!("{text}");
    }
    for last in [9,10] {
        let mut o=Observer::default();
        assert_eq!(o.since(Some(6),7),Some(observer::Restart::AnotherHistory));
        for e in [Event::Clear(8),Event::Restored(Tick(9)),Event::Begin(9),Event::Restored(Tick(0)),
                  Event::Begin(9),Event::Clear(9),Event::Restored(Tick(u64::MAX-1)),
                  Event::Clear(last),Event::Begin(last)] { o.event(e); }
        if last==9 {
            println!("{}",message(|| o.event(Event::Restored(Tick(10)))));
        } else {
            o.event(Event::Restored(Tick(10)));
            assert_eq!(o.since(Some(9),10),Some(observer::Restart::Restore(Tick(10))));
        }
    }
    let mut nonmono=Observer::default();
    nonmono.since(None,0);
    for e in [Event::Begin(1),Event::Clear(10),Event::Restored(Tick(5)),Event::Begin(20),
              Event::Clear(21),Event::Clear(5),Event::Restored(Tick(3))] { nonmono.event(e); }
    assert_eq!(nonmono.since(Some(5),5),Some(observer::Restart::AnotherHistory));
    let mut boundary=Observer::default();
    boundary.since(None,0);
    for i in 5..=7 {
        boundary.event(Event::Begin(i));
        boundary.event(Event::Clear(i));
    }
    boundary.event(Event::Clear(7));
    let mut names=publish::Names::default();
    println!("{}",message(|| names.reserve(usize::MAX)));
    let empty=Looks::default();
    println!("{:?} {}",empty.publication_name_work(),
        message(|| empty.seed_publication_name_work([1,2])));
    for fault in 0..4 {
        let mut view=Looks(Some(Default::default()));
        let names=&mut view.0.as_mut().unwrap().names;
        names.insert("a",7);
        names.insert("b",8);
        if fault==3 { names.seed_withdrawal_rebuild(); }
        let max=u64::MAX;
        view.seed_publication_name_work([[max-1,max],[0,max],[0,max],[0,max-1]][fault]);
        let names=&mut view.0.as_mut().unwrap().names;
        let error=message(|| {
            if fault<2 {names.insert("0",6);} else {names.remove("a");}
        });
        let counts=view.publication_name_work();
        view.seed_publication_name_work([0,0]);
        let names=&view.0.as_ref().unwrap().names;
        println!("{error} {counts:?} {:?} {:?} {:?}",names.get("0"),names.get("a"),names.get("b"));
    }
    let mut observer=Observer::default();
    observer.since(None,0);
    println!("{}",message(|| observer.event(Event::Restored(Tick(0)))));
    for _ in 0..3 { observer.event(Event::Clear(0)); }
    println!("{}",message(|| observer.event(Event::Clear(0))));
}
