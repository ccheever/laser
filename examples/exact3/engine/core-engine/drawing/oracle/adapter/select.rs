    let mut pool = std::collections::BTreeMap::new();
    let mut intern = |s: &str| {
        let next = u32::try_from(pool.len()).unwrap();
        *pool.entry(s.to_owned()).or_insert(next)
    };
    let surfaces: Vec<_> = plan.surfaces.iter().map(|s|intern(plan.str(s.name))).collect();
    let roster: Vec<_> = drawers.iter().map(|s|intern(s)).collect();
    draw_k::ce_requires_draws(&surfaces,&roster).unwrap()
