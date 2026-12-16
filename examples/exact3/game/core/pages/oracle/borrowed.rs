// References from one version must survive growth and slot reuse in
// another version, even if the K arena buffer itself moves.
use exact_game_core::{data, PagedMap};

fn main() {
    let mut a = PagedMap::new();
    for i in 0..1025u32 {
        a.insert([i, i + 1], [i; 33]);
    }
    let mut b = a.clone();
    let first = a.first_key().unwrap();
    let held: Vec<_> = a.iter().step_by(64).collect();
    let digest = a.digest(true);
    for i in (0..1025u32).step_by(2) {
        assert_eq!(b.remove(&[i, i + 1]), Some([i; 33]));
    }
    for i in 1025..8193u32 {
        assert_eq!(b.insert([i, i + 1], [i; 33]), None);
    }
    assert_eq!(*first, [0, 1]);
    for (j, (key, v)) in held.iter().enumerate() {
        let i = 64 * j as u32;
        assert_eq!(**key, [i, i + 1]);
        assert_eq!(**v, [i; 33]);
    }
    assert_eq!(a.digest(false), digest);
    let mut c = b.clone();
    for i in 1..1025u32 {
        c.update(&[i, i + 1], |v| v[0] += 1);
    }
    for m in [&a, &b, &c] {
        let bytes = data::encode(m);
        println!(
            "{} {} {} {}",
            m.len(),
            m.digest(true),
            m.digest(false),
            data::fnv1a(&bytes)
        );
    }
    let mut words = PagedMap::new();
    words.insert(-7i32, f32::from_bits(0x7fc1_2345));
    let mut edited = words.clone();
    let (&k, v) = words.iter().next().unwrap();
    let key = words.first_key().unwrap();
    for i in -7..8192 {
        edited.insert(i, i as f32);
    }
    assert_eq!((*key, k, v.to_bits()), (-7, -7, 0x7fc1_2345));
    println!("{} {}", edited.len(), edited.digest(false));
}
