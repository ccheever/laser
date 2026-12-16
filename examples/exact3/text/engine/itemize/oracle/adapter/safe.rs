        let breaks = utb.unwrap_or_default();
        let concat = utc.unwrap_or_default();
        let clusters = cluster_count.try_into().unwrap();
        let plan = Self::session().flag_plan(0, breaks.len().try_into().unwrap(),
            concat.len().try_into().unwrap(), clusters).unwrap();
        let count = u32::try_from(plan & 0xffff_ffff).unwrap();
        let flags: Vec<u8> = (0..count as usize)
            .map(|i| breaks[i] as u8 | ((concat[i] as u8) << 1)).collect();
        let mut words = vec![0u64; (plan >> 32) as usize];
        let tag=engine_k::te_pack_safe(&flags, count, clusters, &mut words).unwrap();
        let mut store=shape_store();
        assert!(store.save(0,tag,(plan >> 32) as u32,&words).unwrap());
        words.fill(0);
        match store.publish_bits(0,&mut words).unwrap() {
            0 => Self::AllUnsafe,
            1 => Self::AllSafe,
            2 => Self::Inline(words[0]),
            3 => Self::Heap(words.into_boxed_slice()),
            _ => panic!("safe capacity"),
        }
    }

    fn session() -> itemize_owner::host::Session {
        let mut session = itemize_owner::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        session
    }

    pub fn is_safe(&self, idx: usize) -> bool {
        let (tag, words): (u32, &[u64]) = match self {
            Self::AllUnsafe => (0, &[]),
            Self::AllSafe => (1, &[]),
            Self::Inline(w) => (2, core::slice::from_ref(w)),
            Self::Heap(w) => (3, w),
        };
        let answer=shape_store().lookup(0,tag,words,idx as u64).unwrap();
        // Compare both K interfaces at the boundary, including the
        // full-width index that cannot be sent to a u32 bit probe.
        let portable=match Self::session().probe(0, tag, idx as u64).unwrap() {
            0 => false,
            1 => true,
            2 => engine_k::te_bit_safe(words, idx.try_into().unwrap()).unwrap(),
            _ => unreachable!(),
        };
        assert_eq!(portable,answer);
        answer
    }
}
