// Three immutable declaration buffers give build-side labels their
// required static lifetime. The save wire carries ids and field tags.
fn delivery_shape(tag: u32) -> data::Shape {
    use std::sync::OnceLock;
    type Declaration = ([u8; 512], crate::registered::GcDeclaration);
    static SHAPES: [OnceLock<Declaration>; 3] = [const { OnceLock::new() }; 3];
    let (bytes, d) = SHAPES[(tag - 12) as usize].get_or_init(|| {
        let mut bytes = [0; 512];
        let d = crate::registered::gc_registered_shape(tag, &mut bytes).unwrap();
        assert_ne!(d.wire, 0);
        (bytes, d)
    });
    let (wire, names) = bytes.split_at(d.wire as usize);
    let (labels, types) = names.split_at(d.labels as usize);
    let mut wire = data::Reader::new(wire);
    let mut labels = data::Reader::new(labels);
    let mut types = data::Reader::new(&types[..d.types as usize]);
    let mut shape = data::Shape::decode(&mut wire).unwrap();
    fn project(
        shape: &mut data::Shape,
        labels: &mut data::Reader<'static>,
        types: &mut data::Reader<'static>,
    ) -> &'static str {
        let label = labels.str().unwrap();
        let ty = types.str().unwrap();
        match shape {
            data::Shape::Record(r) => {
                r.name = ty;
                for field in &mut r.fields {
                    field.name = project(&mut field.shape, labels, types);
                }
            }
            data::Shape::Option(child) | data::Shape::Seq(child, _) => {
                project(child, labels, types);
            }
            _ => {}
        }
        label
    }
    project(&mut shape, &mut labels, &mut types);
    wire.finish().unwrap();
    labels.finish().unwrap();
    types.finish().unwrap();
    shape
}
