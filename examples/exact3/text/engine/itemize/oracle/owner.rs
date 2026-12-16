#[path = "owner_binding.rs"]
mod binding;

fn main() {
    let mut store = binding::host::Session::new(1).unwrap();
    let mut words = [0; 5];
    store.create(0).unwrap();
    for b in [0, 1, 63, 64, 65, 129, u32::MAX] {
        for c in [0, 1, 64, 129, u32::MAX] {
            for n in [0, 1, 64, 65, 130, u32::MAX] {
                let plan = store.flag_plan(0, b, c, n).unwrap();
                assert_eq!(plan as u32, b.min(c).min(n));
                assert_eq!(plan >> 32, (b.min(c).min(n) as u64).div_ceil(64));
            }
        }
    }
    for i in [0, 63, 64, 0xffff_ffff, 0x1_0000_0000, u64::MAX] {
        assert_eq!(store.probe(0, 0, i).unwrap(), 0);
        assert_eq!(store.probe(0, 1, i).unwrap(), 1);
        assert_eq!(store.probe(0, 2, i).unwrap(), if i < 64 { 2 } else { 0 });
        assert_eq!(
            store.probe(0, 3, i).unwrap(),
            if i <= u32::MAX as u64 { 2 } else { 0 }
        );
    }
    assert!(!store.glyph(0, 0, &mut words).unwrap());
    assert!(!store.append(0, 7, 8, 9, 10, u32::MAX, 1).unwrap());
    assert!(store.append(0, 0, 1, 2, 3, 0, 1).unwrap());
    assert!(!store.append(0, 1, 2, 3, 4, 5, 1).unwrap());
    assert!(!store.publish(0, 2).unwrap());
    assert!(!store.glyph(0, 0, &mut words).unwrap());
    assert!(store.publish(0, 1).unwrap());
    assert!(!store.publish(0, 1).unwrap());
    assert!(!store.append(0, 1, 2, 3, 4, 5, 2).unwrap());
    assert!(!store.glyph(0, 0, &mut words[..4]).unwrap());
    assert!(!store.glyph(0, 1, &mut words).unwrap());
    assert!(store.glyph(0, 0, &mut words).unwrap());
    assert_eq!(words, [0, 1, 2, 3, 0]);
    store.destroy(0).unwrap();
    assert!(store.glyph(0, 0, &mut words).is_err());
    store.create(0).unwrap();
    assert!(store.publish(0, 0).unwrap());
    println!("owner ok");
}
