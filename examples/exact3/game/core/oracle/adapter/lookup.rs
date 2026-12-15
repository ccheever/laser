        match crate::gc::gs_listed_slot(&self.bases, R::LIST.0, R::INDEX).unwrap() {
            4294967296 => {
                let delivery = cfg!(all(target_arch = "wasm32", not(debug_assertions)));
                let name = if delivery { "" } else { type_name::<R>() };
                let mut text = vec![0; name.len() + 128];
                let n = crate::gc::gc_resource_unlisted(name.as_bytes(), delivery, &mut text).unwrap();
                assert_ne!(n, 0);
                let reason = std::str::from_utf8(&text[..n as usize]).unwrap();
                std::panic::panic_any(reason.to_owned())
            }
            4294967297 => panic!("attempt to add with overflow"),
            index => index as usize,
        }
