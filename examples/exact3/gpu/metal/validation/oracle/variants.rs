mod selection {
    mod gm_keys { include!("challenge/abi/gm_keys.rs"); }
    mod gm_visitors { include!("challenge/abi/gm_visitors.rs"); }
    // REFERENCE
    // ADAPTER

    fn shader(ordinal: u32) -> ShaderKey {
        let mut key = [0x80; 32];
        key[28..].copy_from_slice(&ordinal.to_be_bytes());
        ShaderKey(key)
    }

    fn layout(ordinal: u32) -> [u8; 32] {
        let mut digest = [0xff; 32];
        digest[28..].copy_from_slice(&ordinal.to_be_bytes());
        digest
    }

    pub fn compare() -> usize {
        let mut cases = 0;
        for n in [0, 1, 2, 63, 64, 65, 127, 128, 129, 193] {
            let mut shaders = BTreeMap::new();
            // Run 67 equal shader keys across each 64-row boundary. Insert
            // in reverse order to distinguish key order from insertion order.
            for i in (0..n).rev() {
                shaders.insert((shader(i / 67), layout(i)), u64::MAX - i as u64);
            }
            for i in 0..=n {
                let key = shader(i / 67);
                for query in [None, Some(layout(i)), Some(layout(u32::MAX)), Some([0; 32])] {
                    let expected = stock_variant(&shaders, key, query.as_ref());
                    let got = selected_variant(&shaders, key, query.as_ref());
                    assert_eq!(got, expected, "rows={n}, row={i}, query={query:?}");
                    if let (Some(a), Some(b)) = (got, expected) {
                        assert!(std::ptr::eq(a, b));
                    }
                    cases += 1;
                }
            }
            // Replacing and deleting a row must not lend the old value.
            let key = (shader(0), layout(0));
            shaders.insert(key, 0);
            assert_eq!(selected_variant(&shaders, key.0, Some(&key.1)), Some(&0));
            shaders.remove(&key);
            assert_eq!(selected_variant(&shaders, key.0, Some(&key.1)), None);
            assert_eq!(selected_variant(&shaders, shader(u32::MAX), None), None);
            cases += 3;
        }
        cases
    }
}
fn main() { println!("{}", selection::compare()); }
