// Direct misuse and isolation checks on the generated native owner ABI.
extern crate exact_js_api;
#[allow(dead_code)]
mod k {
    include!(env!("K_ABI"));
}
fn main() {
    let mut s = k::host::Session::new(2).unwrap();
    s.create(0).unwrap();
    s.create(1).unwrap();
    assert!(!s.init(0, true).unwrap());
    assert_eq!(s.step(0, 0, &[], 0, false, 0, 0).unwrap(), 0);
    assert!(!s.publish(0, b"", b"", b"", 0).unwrap());
    let mut words = [0, u64::MAX, 12345, 1, 0, 1, u64::MAX];
    let mut code = [9, 8, 7];
    assert!(!s.configure(0, &words, &[255], &code, 2).unwrap());
    assert!(s.configure(0, &words, b"js", &code, 2).unwrap());
    assert!(!s.configure(0, &words, b"reinit", &[], 0).unwrap());
    words[2] = 0;
    code.fill(0);
    let mut name = [0; 2];
    assert_eq!(s.module(0, &mut name, &mut code).unwrap(), 2);
    assert_eq!((&name, code), (b"js", [9, 8, 7]));
    assert!(s.config(0, &mut words).unwrap());
    assert_eq!(words, [0, u64::MAX, 12345, 1, 0, 1, u64::MAX]);
    assert!(!s.config(1, &mut words).unwrap());
    assert!(!s.init(0, false).unwrap());
    assert!(s.init(0, true).unwrap());
    assert!(!s.init(0, true).unwrap());
    assert!(s.signature(0, b"a", 1, false).unwrap());
    assert!(s.signature(0, b"ab", 2, true).unwrap());
    assert_eq!(s.find(0, b"ab").unwrap(), 1);
    assert_eq!(s.find(0, b"a").unwrap(), 0);
    assert_eq!(s.find(0, b"a\0").unwrap(), u32::MAX);
    assert_eq!(s.find(1, b"a").unwrap(), u32::MAX);
    assert_eq!(s.step(0, 0, &[], 0, false, 0, 0).unwrap(), 5);
    assert_eq!(s.pending_fault(0).unwrap(), 9);
    assert!(!s.publish(0, &[255], &[], &[], 0).unwrap());
    assert_eq!(s.step(0, 0, &[6], 0, false, 0, 0).unwrap(), 0);
    assert!(s.publish(0, b"a", b"bad", &[], 0).unwrap());
    assert!(!s.publish(0, b"a", b"bad", &[], 0).unwrap());
    assert_eq!(s.records(1).unwrap(), 0);
    assert_eq!(s.records(0).unwrap(), 1);
    assert!(!s.signature(0, b"later", 1, false).unwrap());
    let mut row = [0; 4];
    assert!(s.read(0, 0, &mut row).unwrap());
    assert_eq!(row, [0, 0, 9, 0]);
    assert!(!s.read(0, 1, &mut row).unwrap());
    println!("session passed");
}
