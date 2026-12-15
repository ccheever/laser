    fn seal(&self, slot: &Slot, operation: u32) -> u64 {
        let stamp = slot.stamp.get();
        let mut bytes = [0; 128];
        let result = crate::gc::gc_seal_claim(
            operation, slot.content, self.refuse_insert.is_some(),
            stamp.known, stamp.digest, &mut bytes,
        ).unwrap();
        let text = std::str::from_utf8(&bytes[..result.written as usize]).unwrap();
        match result.status {
            0 => result.digest,
            1 => {
                // A failed assert carries a static str. Use the interned
                // spelling after checking the exact bytes K produced.
                const STATIC: &str = "content uses its initialiser";
                assert_eq!(text, STATIC);
                std::panic::panic_any(STATIC)
            }
            2 => std::panic::panic_any(text.to_owned()),
            3 => {
                #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
                (self.refuse_insert.unwrap())(slot.name);
                #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
                {
                    let (left, right) = text.split_at(result.split as usize);
                    panic!("{left}{}{right}", slot.name)
                }
            }
            _ => unreachable!(),
        }
    }

    pub fn content_digest(&self, slot: usize) -> u64 {
        self.seal(&self.slots[slot], 2)
    }
