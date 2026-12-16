fn resident_info(c: &CapabilityInfo) -> resident_k::SesCapability {
    use exact_engine_api::{Kind, Recovery};
    let kind = match c.kind {
        Kind::OneShot => 0,
        Kind::Subscription => 1,
        Kind::Durable(Recovery::Idempotent) => 2,
        Kind::Durable(Recovery::Unknown) => 3,
    };
    resident_k::SesCapability { session: c.session, generation: c.generation, owner: c.owner, kind, ticket: c.ticket }
}

fn delta(before: &BTreeSet<MountKey>, now: &BTreeSet<MountKey>) -> Mounts {
    // Intern key vectors once for the two borrowed ordered sets.
    let keys = before.iter().chain(now).map(|r| &r.keys).collect::<BTreeSet<_>>();
    let ranks: BTreeMap<_, _> = keys.into_iter().enumerate().map(|(i,k)| (k, u32::try_from(i+1).unwrap())).collect();
    let project = |set: &BTreeSet<MountKey>| set.iter().map(|m| resident_k::SesMount {
        address: m.address, keys: ranks[&m.keys],
    }).collect::<Vec<_>>();
    let mut a = vec![0; now.len()];
    let mut b = vec![0; before.len()];
    let result = resident_k::ses_resident_delta(&project(before), &project(now), before.len().try_into().unwrap(), now.len().try_into().unwrap(), &mut a, &mut b).unwrap();
    assert_eq!(result.ended, 1);
    let select = |set: &BTreeSet<MountKey>, indices: &[u32]| {
        let rows: Vec<_> = set.iter().collect();
        indices.iter().map(|&i| rows[i as usize].clone()).collect()
    };
    (select(now, &a[..result.added as usize]), select(before, &b[..result.removed as usize]), true)
}
