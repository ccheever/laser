// Validate the generated owner ABI independently of the layout solver.
#[allow(dead_code)]
mod bindings {
    include!(concat!(env!("LC_LIB"), "/measurements.rs"));
}
use bindings::host::Session;

#[test]
fn observer_lifecycle() {
    let mut s = Session::new(2).unwrap();
    let mut words = [-1, -2, 3, 4, 5, 6, 7, 8, 9, 10];
    assert!(s.work(0, false).is_err());
    s.create(0).unwrap();
    s.create(1).unwrap();
    assert_eq!(s.work(0, true), Ok(0));
    assert_eq!(s.work(0, false), Ok(0));
    assert_eq!(s.observe(0, 0, 5, true, &words), Ok(0));
    assert_eq!(s.observe(0, 1, 5, false, &words), Ok(0));
    assert_eq!(s.observe(0, 2, 4, true, &words), Ok(0));
    assert_eq!(s.observe(0, 2, 5, true, &[]), Ok(0));
    assert_eq!(s.observe(0, 2, 5, true, &words[..9]), Ok(2));
    assert_eq!(s.observe(0, 2, 5, true, &words), Ok(1));
    assert_eq!(s.agrees(0, 0, &words), Ok(false));
    assert_eq!(s.agrees(0, 1, &words), Ok(true));
    assert_eq!(s.agrees(1, 1, &words), Ok(false));
    assert_eq!(s.work(0, true), Ok(2));
    assert_eq!(s.work(0, false), Ok(1));
    assert_eq!(s.work(1, true), Ok(1));
    assert_eq!(s.work(1, false), Ok(0));
    words[2] = 42;
    assert_eq!(s.agrees(0, 1, &words), Ok(false));
    assert_eq!(s.observe(0, 2, 8, true, &words), Ok(1));
    assert_eq!(s.agrees(0, 1, &words), Ok(true));
    assert_eq!(s.work(0, false), Ok(2));
    assert_eq!(s.work(0, true), Ok(4));
    s.destroy(0).unwrap();
    assert!(s.agrees(0, 1, &words).is_err());
    s.create(0).unwrap();
    assert_eq!(s.agrees(0, 1, &words), Ok(false));
    assert_eq!(s.work(0, false), Ok(0));
    assert_eq!(s.work(0, true), Ok(1));
    s.restart();
    assert!(s.work(1, true).is_err());
}
