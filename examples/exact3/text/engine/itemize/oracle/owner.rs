#[path = "owner_binding.rs"]
mod binding;

fn main() {
    let mut store = binding::host::Session::new(1).unwrap();
    let mut words = [0; 5];
    store.create(0).unwrap();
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
