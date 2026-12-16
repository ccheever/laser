        let Self::Instance { key, .. } = self else { return None };
        // This is the resolved canonical projection, never a payload offset.
        let word = crate::kv::gc_owner_ordered_ordinal(true, key, channel.as_bytes()).unwrap();
        (word != 0).then_some(word as u32)
