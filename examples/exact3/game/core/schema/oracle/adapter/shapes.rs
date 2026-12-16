// Canonical headers omit capacities. Transport each beside its node,
// including the planned bit for each enum payload.
fn capacities(s: &Shape, caps: &mut Vec<u32>) {
    shape_marks(s, caps, true)
}
fn shape_marks(s: &Shape, caps: &mut Vec<u32>, planned: bool) {
    caps.push(match s {
        Shape::Seq(_, c) | Shape::Str(c) => c.0,
        _ => u32::MAX,
    });
    match s {
        Shape::Record(r) => {
            for f in &r.fields {
                shape_marks(&f.shape, caps, planned);
            }
        }
        Shape::Enum(e) => {
            for v in &e.variants {
                caps.push(if planned { v.planned.0 as u32 } else { u32::MAX });
                for f in &v.fields {
                    shape_marks(&f.shape, caps, planned);
                }
            }
        }
        Shape::Seq(s, _) | Shape::Array(s, _) | Shape::Option(s) => shape_marks(s, caps, planned),
        _ => {}
    }
}
