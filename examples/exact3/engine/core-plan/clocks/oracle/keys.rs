#[test]
fn cp_clock_generated_keys() {
    use crate::clock_abi as k;
    let mut seed = 41u64;
    let mut count = 0;
    let mut invalid = 0;
    let mut slot = [1, 1, 0, 0, 0, 1, 0];
    let mut key = Vec::new();
    for i in 0..1_500_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut raw = seed.to_le_bytes();
        if i % 4 != 0 {
            for b in &mut raw {
                *b &= 127;
            }
        }
        let input = &raw[..(i % 9)];
        let mut update = [0; 7];
        let result = k::cp_gate_step(
            16,
            10,
            1.,
            false,
            0.,
            true,
            1,
            0,
            input,
            &key,
            &slot,
            &mut update,
        );
        if let Ok(s) = std::str::from_utf8(input) {
            let v = TimerKey::from_value(&Value::str(s)).unwrap();
            let old = TimerKey::Str(String::from_utf8(key.clone()).unwrap());
            if v == old {
                assert_eq!(result, Ok(4), "equal key {i} {input:?}");
            } else {
                assert_eq!(result, Ok(0), "changed key {i} {input:?}");
                key.resize(input.len(), 0);
                assert_eq!(
                    k::cp_clocks_apply(&update, input, &mut slot, &mut key),
                    Ok(0)
                );
                assert_eq!(
                    TimerKey::Str(String::from_utf8(key.clone()).unwrap()),
                    v,
                    "copy {i} {input:?}"
                );
            }
        } else {
            invalid += 1;
            assert_eq!(result, Ok(3), "malformed key {i} {input:?}");
        }
        count += 1;
    }
    println!("GENERATED keys {count} {invalid}");
}
