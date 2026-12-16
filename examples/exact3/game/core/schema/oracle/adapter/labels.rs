fn labels(s: &Shape, label: &str, w: &mut data::Writer) {
    w.str(label);
    match s {
        Shape::Record(r) => {
            for f in &r.fields {
                labels(&f.shape, f.name, w);
            }
        }
        Shape::Enum(e) => {
            for v in &e.variants {
                w.str(v.name);
                for f in &v.fields {
                    labels(&f.shape, f.name, w);
                }
            }
        }
        Shape::Array(i, _) | Shape::Seq(i, _) | Shape::Option(i) => labels(i, "", w),
        _ => {}
    }
}
