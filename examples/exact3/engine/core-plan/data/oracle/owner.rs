include!("journal/journal.rs");
fn main() {
    let mut journal = host::Session::new(2).unwrap();
    journal.create(0).unwrap();
    journal.create(1).unwrap();
    assert_eq!(journal.remember(0, 3).unwrap(), 1 << 32);
    assert_eq!(journal.remember(0, 3).unwrap(), 0);
    assert_eq!(journal.remember(1, 8).unwrap(), 1 << 32);
    assert_eq!(journal.remember(1, 3).unwrap(), (1 << 32) | 1);
    assert_eq!(journal.append(0, &[3, 1], true).unwrap(), 2);
    assert_eq!(journal.read(0, 0).unwrap(), 3);
    assert_eq!(journal.append(0, &[2, 1], false).unwrap(), 3);
    assert_eq!(journal.read(0, 0).unwrap(), 0xffffffff00000001);
    assert_eq!(journal.read(0, 2).unwrap(), 3);
    assert_eq!(journal.read(0, 3).unwrap(), u64::MAX);
    assert_eq!(journal.read(1, 0).unwrap(), u64::MAX);
    #[cfg(limited)]
    {
        assert_eq!(journal.append(0, &[4, 5], false).unwrap(), u32::MAX);
        assert_eq!(journal.read(0, 2).unwrap(), 3);
        assert_eq!(journal.read(0, 3).unwrap(), u64::MAX);
    }
    // Reuse the spare slot left by deduplication or a refused append.
    assert_eq!(journal.append(0, &[0], false).unwrap(), 4);
    assert_eq!(journal.read(0, 0).unwrap(), 0xffffffff00000000);
    journal.destroy(0).unwrap();
    journal.create(0).unwrap();
    assert_eq!(journal.read(0, 0).unwrap(), u64::MAX);
    assert_eq!(journal.remember(0, 3).unwrap(), 1 << 32);
    assert_eq!(journal.remember(1, 3).unwrap(), 1);
}
