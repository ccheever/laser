#![allow(dead_code, unused_imports)]
include!(env!("LABI_OWNER"));
fn main() {
    let mut k = host::Session::new(1).unwrap();
    k.create(0).unwrap();
    assert_eq!(k.select(0, 9, 0, false).unwrap(), 1);
    assert_eq!(k.select(0, 9, 1, false).unwrap(), 2);
    assert_eq!(k.select(0, 9, 1, true).unwrap(), 3);
    for line in include_str!(env!("LABI_SIMPLE")).lines() {
        let wire = line.split_whitespace().last().unwrap();
        let data: Vec<_> = (0..wire.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&wire[i..i + 2], 16).unwrap())
            .collect();
        assert!(k.publish(0, &data).unwrap());
        let mut dst = vec![0; data.len()];
        assert_eq!(k.copy(0, &mut dst).unwrap() as usize, data.len());
        assert_eq!(dst, data);
    }
}
