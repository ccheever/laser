#[path = "ownerabi/gvcompiler.rs"]
mod compiler;
use compiler::host::Session;

fn main() {
    let mut plain = Session::new(1).unwrap();
    plain.create(0).unwrap();
    outstanding_products(&mut plain);
    assert!(plain.balanced(0, 0).unwrap());
    // Reuse storage after the growth test. A stale claim must leave
    // the new record untouched, even when the new call is probed.
    let ticket = plain.begin(0, 7, 0, 1).unwrap();
    assert_eq!(ticket, 1026);
    assert_eq!(plain.reply(0, ticket, 73, 0).unwrap(), 0);
    assert!(plain.finish(0, ticket, 0, 0, 0, 0, &mut [0; 2]).unwrap());
    assert_eq!(plain.claim(0, ticket - 1, &mut [0; 6]).unwrap(), 0);
    assert_eq!(plain.claim(0, ticket, &mut [0; 6]).unwrap(), 73);
    assert_eq!(plain.count(0).unwrap(), 1);
    allocation_refusals();
    queued_tasks();
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    assert!(s.initial(0).unwrap());
    assert_eq!(s.current(0).unwrap(), 0);
    assert_eq!(s.batch(0, 1).unwrap(), 1);
    assert_eq!(s.current(0).unwrap(), 1);
    assert_eq!(s.flags(0, 0).unwrap(), 2);
    assert_eq!(s.turn(0, 2, 0).unwrap(), 0);
    assert_eq!(s.turn(0, 2, 1).unwrap(), 3);
    assert_eq!(s.turn(0, 1, 1).unwrap(), 2);
    assert!(s.signal(0, 1).unwrap());
    assert_eq!(s.turn(0, 2, 1).unwrap(), 1);
    assert_eq!(s.batch(0, 0).unwrap(), 2);
    assert!(!s.signal(0, 1).unwrap());
    assert_eq!(s.turn(0, 2, 0).unwrap(), 0);
    assert_eq!(s.turn(0, 0, 0).unwrap(), 1);
    assert_eq!(s.flags(0, 0).unwrap(), 0);
    assert!(s.deal(0, 2, -4).unwrap());
    assert_eq!(s.flags(0, 1).unwrap(), 1);
    assert_eq!(
        s.flags(0, 1).unwrap(),
        (u64::from((-4i32) as u32) << 32) | 5
    );
    assert_eq!(s.flags(0, 1).unwrap(), 1);
    assert_eq!(s.lost(0).unwrap(), 0);
    assert!(!s.observe(0, 0, -4).unwrap());
    assert!(!s.observe(0, 1, 2).unwrap());
    assert!(s.observe(0, 1, -4).unwrap());
    assert_eq!(s.lost(0).unwrap(), 1);
    assert!(!s.observe(0, 1, -4).unwrap());
    for (script, fault, panic, expected) in [(0, 1, 1, 0), (1, 0, 0, 1), (1, 1, 0, 2), (1, 0, 1, 2)]
    {
        assert_eq!(s.injection(0, script, fault, panic).unwrap(), expected);
    }
    assert_eq!(s.nanos(0).unwrap(), 0);
    assert_eq!(s.wait_ms(0).unwrap(), 0);
    assert!(!s.waiting(0, 0).unwrap());
    assert!(s.meet(0, 2, 47).unwrap());
    assert_eq!(s.wait_ms(0).unwrap(), 47);
    assert_eq!(s.begin(0, 17, 1, 1).unwrap(), 1);
    assert!(s.waiting(0, 0).unwrap());
    assert!(!s.waiting(0, 1).unwrap());
    assert_eq!(s.begin(0, 21, 0, 1).unwrap(), 2);
    assert!(!s.waiting(0, 0).unwrap());
    let mut row = [0; 6];
    let mut dst = [0; 2];
    assert_eq!(s.count(0).unwrap(), 0);
    assert!(!s.read(0, 0, &mut row).unwrap());
    assert!(!s.finish(0, 3, 7, 23, 11, 13, &mut dst).unwrap());
    let mut loan = [9; 6];
    assert_eq!(s.claim(0, 2, &mut loan).unwrap(), 0);
    assert!(!s.finish(0, 2, 7, 23, 11, 13, &mut dst).unwrap());
    assert_eq!(s.reply(0, 3, 44, 0).unwrap(), 1<<32);
    assert_eq!(s.reply(0, 2, 44, 0).unwrap(), 0);
    assert_eq!(s.reply(0, 2, 45, -1).unwrap(), 1<<32);
    assert_eq!(s.claim(0, 2, &mut loan).unwrap(), 0);
    assert!(!s.finish(0, 2, 7, 23, 11, 13, &mut dst[..1]).unwrap());
    assert!(s.finish(0, 2, 7, 23, 11, 13, &mut dst).unwrap());
    assert_eq!(dst, [44, 0]);
    assert_eq!(s.count(0).unwrap(), 1);
    assert!(s.read(0, 0, &mut row).unwrap());
    assert_eq!(row, [7, 23, 11, 13, 2, 0]);
    assert!(!s.read(0, 0, &mut row[..5]).unwrap());
    assert!(!s.read(0, 1, &mut row).unwrap());
    assert!(!s.finish(0, 2, 7, 23, 11, 13, &mut dst).unwrap());
    assert_eq!(s.reply(0,1,0,-1).unwrap(), -1);
    assert!(s.finish(0, 1, 8, 55, 17, 19, &mut dst).unwrap());
    assert_eq!(dst, [0, u32::MAX as u64]);
    assert!(!s.finish(0, 1, 8, 55, 17, 19, &mut dst).unwrap());
    assert_eq!(s.count(0).unwrap(), 2);
    assert!(s.read(0, 1, &mut row).unwrap());
    assert_eq!(row, [8, 55, 17, 19, 1, 1]);
    assert_eq!(s.claim(0,1,&mut loan).unwrap(),0);
    assert_eq!(s.claim(0,2,&mut loan[..5]).unwrap(),0);
    assert_eq!(s.claim(0,2,&mut loan).unwrap(),44);
    assert_eq!(loan,[10,0,0,0,0,0]);
    assert_eq!(s.claim(0,2,&mut loan).unwrap(),0);
    assert_eq!(s.nanos(0).unwrap(), 23);
    assert_eq!(s.millis(0).unwrap(), 23.0 / 1e6);
    assert_eq!(s.batch(0, 0).unwrap(), 3);
    assert!(!s.signal(0, 4).unwrap());
    assert_eq!(s.turn(0, 2, 0).unwrap(), 0);
}

fn allocation_refusals() {
    for probe in [0, 1] {
        let mut s = Session::new(1).unwrap();
        s.create(0).unwrap();
        assert!(s.refusal(0, probe, 0).unwrap());
        // A non-probed reservation must never pop an older log row.
        let mut mixed = Session::new(1).unwrap();
        mixed.create(0).unwrap();
        assert!(mixed.refusal(0, 0, 1).unwrap());
        assert_eq!(mixed.reservations(0).unwrap(), 1);
        let mut empty = Session::new(1).unwrap();
        empty.create(0).unwrap();
        assert!(empty.exhaust(0).unwrap());
        assert_eq!(empty.begin(0,7,0,probe).unwrap(),0);
        assert!(empty.balanced(0,0).unwrap());
    }
}

fn queued_tasks() {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut out = [0; 4];
    let one = [1u64<<44,2,3,4];
    let two = [5,6,7,0];
    assert_eq!(s.schedule(0,&one[..3]).unwrap(),0);
    assert_eq!(s.schedule(0,&one).unwrap(),1);
    assert_eq!(s.schedule(0,&two).unwrap(),2);
    assert!(!s.dispatch(0,3,1,&mut out).unwrap());
    assert!(!s.dispatch(0,2,2,&mut out).unwrap());
    assert!(!s.dispatch(0,2,1,&mut out[..3]).unwrap());
    assert!(s.dispatch(0,1,0,&mut []).unwrap());
    assert!(!s.dispatch(0,1,1,&mut out).unwrap());
    assert!(s.dispatch(0,2,1,&mut out).unwrap());
    assert_eq!(out,two);
    assert!(!s.dispatch(0,2,1,&mut out).unwrap());
    assert_eq!(s.begin(0,7,0,1).unwrap(),3);
    assert_eq!(s.schedule(0,&one).unwrap(),4);
    assert!(s.dispatch(0,4,1,&mut out).unwrap());
    assert_eq!(out,one);
    assert!(s.exhaust(0).unwrap());
    assert_eq!(s.schedule(0,&one).unwrap(),0);
}

include!("growth.in");
