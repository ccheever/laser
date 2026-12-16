impl EnvelopeManifest {
    pub fn from_plan(plan: &Plan) -> Self {
        let (s, p) = pack_capabilities(plan);
        let mut pool = vec![0; ss_bindings::extent(s.len() + p.len() * 24 + 128)];
        let mut m = vec![0; ss_bindings::extent(p.len() * 4 + 7)];
        let mut buf = vec![0; pool.len()];
        loop {
            let result = ss_bindings::ffi::ss_envelope_manifest_from_plan(
                &s, &p, &mut pool, &mut m, &mut buf,
            )
            .unwrap();
            if result != 8 {
                assert_ne!(result >> 32, 0);
                break;
            }
            pool.resize(ss_bindings::grow(pool.len()), 0);
            buf.resize(pool.len(), 0);
        }
        let name = |i: usize| {
            let at = m[i] as u32 as usize;
            std::str::from_utf8(&pool[at..at + (m[i] >> 32) as usize])
                .unwrap()
                .to_owned()
        };
        let range = |i: usize| m[i] as usize..m[i + 1] as usize;
        let pairs = |i: usize| {
            (0..m[i + 1] as usize)
                .map(|j| {
                    let k = m[i] as usize + j * 2;
                    (name(k), name(k + 1))
                })
                .collect()
        };
        Self {
            linked_primitives: range(0).map(name).collect(),
            forma_tokens: range(1).map(name).collect(),
            components: range(2)
                .step_by(5)
                .map(|i| ComponentSignature {
                    name: name(i),
                    props: pairs(i + 2),
                    slots: vec![],
                    schema_hash: m[i + 1],
                })
                .collect(),
            server_actions: range(3).map(name).collect(),
            server_action_params: range(4)
                .step_by(3)
                .map(|i| (name(i), pairs(i + 1)))
                .collect(),
        }
    }
}
