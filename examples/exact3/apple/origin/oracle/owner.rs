#[path = "qabi/queue.rs"]
mod queue;
fn main() {
    let mut q = queue::host::Session::new(2).unwrap();
    assert!(q.count(0).is_err());
    q.create(0).unwrap();
    q.create(1).unwrap();
    assert_eq!(q.base(0).unwrap(), 0);
    assert!(q.calibrate(0, (-0.0f64).to_bits()).unwrap());
    assert_eq!(q.base(0).unwrap(), (-0.0f64).to_bits());
    assert_eq!(q.base(1).unwrap(), 0);
    assert!(q.calibrate(0, 42).unwrap());
    let mut m = [2, 7, 19, 34, 1, 9, 12, 88];
    for i in 0..1000 {
        m[1] = i;
        assert!(q.push(0, &m, b"kept").unwrap());
        assert_eq!(q.count(0).unwrap(), i as u32 + 1);
    }
    assert!(q.held(0, 34, 1).unwrap());
    assert_eq!(q.count(1).unwrap(), 0);
    let mut meta = [0; 8];
    for i in 0..1000 {
        assert!(!q.pop(0, &mut meta, &mut [0; 3]).unwrap());
        assert_eq!(q.size(0).unwrap(), 4);
        let mut dst = [0; 4];
        assert!(q.pop(0, &mut meta, &mut dst).unwrap());
        m[1] = i;
        assert_eq!(meta, m);
        assert_eq!(q.count(0).unwrap(), 999 - i as u32);
        assert_eq!(dst, *b"kept");
    }
    assert!(!q.held(0, 34, 1).unwrap());
    assert_eq!(q.size(0).unwrap(), 0);
    assert!(q.push(0, &m, b"drop").unwrap());
    assert!(q.cancel(0).unwrap());
    assert_eq!(q.count(0).unwrap(), 0);
    assert_eq!(q.base(0).unwrap(), 42);
    q.destroy(0).unwrap();
    assert!(q.count(0).is_err());
    q.create(0).unwrap();
    assert_eq!(q.base(0).unwrap(), 0);
    assert_eq!(q.count(0).unwrap(), 0);
    q.destroy(0).unwrap();
    q.destroy(1).unwrap();
    println!("1000");
}
