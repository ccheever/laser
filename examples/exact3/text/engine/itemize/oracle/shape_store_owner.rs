#[path = "binding.rs"]
mod binding;

fn new() -> binding::host::Session {
    let mut store = binding::host::Session::new(1).unwrap();
    store.create(0).unwrap();
    store
}

fn main() {
    let mut x = new();
    let mut dst = [0; 3];
    assert_eq!(x.publish_bits(0, &mut dst).unwrap(), 4);
    assert!(!x.save(0, 4, 3, &[]).unwrap());
    assert!(!x.save(0, 2, 3, &[]).unwrap());
    assert!(!x.save(0, 2, 3, &[0, 1]).unwrap());
    assert!(x.save(0, 2, 3, &[u64::MAX]).unwrap());
    assert!(!x.save(0, 2, 3, &[0]).unwrap());
    assert_eq!(x.publish_bits(0, &mut dst).unwrap(), 4);
    assert_eq!(x.publish_bits(0, &mut dst[..1]).unwrap(), 2);
    assert_eq!(dst[0], u64::MAX);
    for tag in [0, 1] {
        let mut y = new();
        assert!(y.save(0, tag, 0, &[1, 2]).unwrap());
        assert_eq!(y.publish_bits(0, &mut dst).unwrap(), tag);
        for i in [0, 1, 63, 64, 128, u64::MAX] {
            assert_eq!(y.lookup(0, tag, &[], i).unwrap(), tag == 1);
        }
    }
    let mut y = new();
    let words = [1, 1 << 63, 5];
    assert!(!new().save(0, 3, 2, &words).unwrap());
    assert!(y.save(0, 3, 3, &words).unwrap());
    assert_eq!(y.publish_bits(0, &mut dst[..2]).unwrap(), 4);
    assert_eq!(y.publish_bits(0, &mut dst).unwrap(), 3);
    assert_eq!(dst, words);
    for i in 0..=192 {
        assert_eq!(
            y.lookup(0, 3, &words, i).unwrap(),
            matches!(i, 0 | 127 | 128 | 130)
        );
        assert_eq!(y.lookup(0, 2, &[1 << 63], i).unwrap(), i == 63);
    }
    assert!(!y.lookup(0, 3, &words, u64::MAX).unwrap());
    assert!(!y.lookup(0, 2, &[], 0).unwrap());
    assert!(!y.lookup(0, 2, &[1, 2], 0).unwrap());
    assert!(!y.lookup(0, 4, &[1], 0).unwrap());
    assert!(!y.lookup(0, 3, &[], 0).unwrap());
    let bad = u32::MAX;
    let mut x = new();
    assert!(!x.cancel_wait(0).unwrap());
    assert_eq!(x.deliver(0, 0, 9).unwrap(), bad);
    assert!(!x.issue(0, 1, 0, 0, 1, 0, 1).unwrap());
    assert!(!x.issue(0, bad, 0, 0, 1, 0, 1).unwrap());
    assert!(!x.issue(0, 0, 2, 0, 1, 0, 1).unwrap());
    assert!(x.issue(0, 0, 0, 0, 1, 0, 1).unwrap());
    assert!(x.issue(0, 0, 0, 0, 1, 0, 1).unwrap());
    assert!(!x.issue(0, 0, 1, 0, 1, 0, 1).unwrap());
    assert!(!x.issue(0, 0, 0, 0, 1, 1, 1).unwrap());
    assert!(!x.issue(0, 0, 0, 0, 1, 0, 0).unwrap());
    assert!(!x.issue(0, 1, 0, 0, 1, 0, 1).unwrap());
    assert_eq!(x.deliver(0, 1, 9).unwrap(), bad);
    assert_eq!(x.deliver(0, 0, bad).unwrap(), bad);
    assert_eq!(x.deliver(0, 0, 9).unwrap(), 9);
    assert_eq!(x.deliver(0, 0, 9).unwrap(), bad);
    assert!(!x.issue(0, 0, 0, 0, 1, 0, 1).unwrap());
    assert!(!x.issue(0, 2, 0, 0, 1, 0, 1).unwrap());
    assert!(x.issue(0, 1, 1, 0, 1, 0, 1).unwrap());
    assert_eq!(x.deliver(0, 1, 0).unwrap(), 0);
    assert!(!x.issue(0, 1, 1, 0, 1, 0, 1).unwrap());
    let mut y = new();
    assert!(y.issue(0, 0, 1, 0, 1, 0, 1).unwrap());
    assert!(y.cancel_wait(0).unwrap());
    assert!(!y.cancel_wait(0).unwrap());
    assert_eq!(y.deliver(0, 0, 0).unwrap(), bad);
    assert!(!y.issue(0, 1, 1, 0, 1, 0, 1).unwrap());
    println!("shape_store ok");
}
