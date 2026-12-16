#[path = "../ownerabi/gvcompiler.rs"]
mod compiler;
use compiler::host::Session;

fn main() {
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
    assert!(!s.finish(0, 3, 44, 0, 7, 23, 11, 13, &mut dst).unwrap());
    assert!(s.finish(0, 2, 44, 0, 7, 23, 11, 13, &mut dst).unwrap());
    assert_eq!(dst, [44, 0]);
    assert_eq!(s.count(0).unwrap(), 1);
    assert!(s.read(0, 0, &mut row).unwrap());
    assert_eq!(row, [7, 23, 11, 13, 2, 0]);
    assert!(!s.read(0, 0, &mut row[..5]).unwrap());
    assert!(!s.read(0, 1, &mut row).unwrap());
    assert!(s.finish(0, 1, 0, -1, 8, 55, 17, 19, &mut dst).unwrap());
    assert_eq!(dst, [0, u32::MAX as u64]);
    assert!(!s.finish(0, 1, 0, -1, 8, 55, 17, 19, &mut dst).unwrap());
    assert_eq!(s.count(0).unwrap(), 2);
    assert!(s.read(0, 1, &mut row).unwrap());
    assert_eq!(row, [8, 55, 17, 19, 1, 1]);
    assert_eq!(s.nanos(0).unwrap(), 23);
    assert_eq!(s.millis(0).unwrap(), 23.0 / 1e6);
    assert_eq!(s.batch(0, 0).unwrap(), 3);
    assert!(!s.signal(0, 4).unwrap());
    assert_eq!(s.turn(0, 2, 0).unwrap(), 0);
}
