// Loan of the strings, derives and code span columns in core-plan's layout.
pub fn project(plan: &exact_plan::Plan) -> (Vec<u32>, Vec<u8>) {
    let mut p = vec![0; 28];
    let mut text = Vec::new();
    p[0] = p.len() as u32;
    for s in plan.strings.iter() {
        p.extend([text.len() as u32, s.len() as u32]);
        text.extend_from_slice(s.as_bytes());
    }
    p[1] = p.len() as u32;
    for d in plan.derives.iter() {
        p.extend([d.body.offset, d.body.len, d.owner.map_or(u32::MAX, |v| v.0),
                  d.unsettled as u32, d.ty.0]);
    }
    p[2] = p.len() as u32;
    p[26] = p.len() as u32;
    plan.each_code(&mut |c| p.extend([c.offset, c.len]));
    p[27] = p.len() as u32;
    (p, text)
}
