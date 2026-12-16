    let ranks=super::draw_resources::NamePages::plan(plan);
    let mut pool = Vec::new();
    let mut ends = vec![0];
    for s in plan.strings.iter() {
        pool.extend_from_slice(&ranks.rank(s).to_be_bytes());
        ends.push(u32::try_from(pool.len()).unwrap());
    }
    let mut order = vec![0; ends.len()];
    assert_eq!(draw_k::ce_drawing_names(&pool, &ends, &mut order).unwrap(), 0);
    let id = |s: &str| draw_k::ce_drawing_name(&pool, &ends, &order, &ranks.rank(s).to_be_bytes()).unwrap();
    let surfaces: Vec<_> = plan.surfaces.iter().map(|s| id(plan.str(s.name))).collect();
    let roster: Vec<_> = drawers.iter().map(|s| id(s)).collect();
    draw_k::ce_requires_draws(&surfaces, &roster).unwrap()
