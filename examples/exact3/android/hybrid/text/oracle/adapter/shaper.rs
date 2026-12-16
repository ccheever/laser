pub fn invalidate_env(engine: &mut CoreEngine) -> u64 {
    let host = |engine: &CoreEngine| {
        engine
            .tier2_host_handle()
            .is_some_and(|h| h.is::<Box<dyn Tier2SessionOps>>())
    };
    let mut op = crate::ah_k::ah_tier_request(0, host(engine)).unwrap();
    let mut revision = 0;
    loop {
        match op {
            0 => return revision,
            1 => {
                revision = engine
                    .tier2_host_handle()
                    .unwrap()
                    .downcast_ref::<Box<dyn Tier2SessionOps>>()
                    .unwrap()
                    .reset_and_bump()
            }
            2 => engine.set_layout_env_revision(revision),
            _ => unreachable!(),
        }
        op = crate::ah_k::ah_tier_reply(op).unwrap();
    }
}

fn visit_faces(engine: &CoreEngine, start: usize, mut add: impl FnMut(u32, u32, u32, &str)) {
    let host = engine
        .tier2_host_handle()
        .and_then(|h| h.downcast_ref::<Box<dyn Tier2SessionOps>>());
    let mut op = crate::ah_k::ah_tier_request(1, host.is_some()).unwrap();
    loop {
        match op {
            0 => return,
            3 => {
                for (i, key) in host.unwrap().face_entries_since(start) {
                    add(0, i, 0, &key)
                }
            }
            4 => add(4, host.unwrap().face_count() as u32, 0, ""),
            _ => unreachable!(),
        }
        op = crate::ah_k::ah_tier_reply(op).unwrap();
    }
}
