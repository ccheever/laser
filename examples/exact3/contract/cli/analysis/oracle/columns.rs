fn columns(plan: &Plan, check: &Check<'_>) -> (Vec<u8>, Vec<u64>, Vec<u64>, Vec<u32>) {
    let mut flags = vec![];
    let mut steps = vec![];
    let mut instances = vec![];
    for b in check.bounds() {
        let mut tag = match b.site {
            Site::RenderRegion(id) => 4 | ((plan.region(id).kind == RegionKind::Each) as u8) << 3,
            _ => 0,
        };
        steps.push(if let Bound::AtMost(n) = b.steps {
            n
        } else {
            tag |= 1;
            0
        });
        instances.push(if let Bound::AtMost(n) = b.instances {
            n
        } else {
            tag |= 2;
            0
        });
        flags.push(tag);
    }
    let maxima = plan.list_maxima.iter().map(|r| r.maximum.into()).collect();
    (flags, steps, instances, maxima)
}
