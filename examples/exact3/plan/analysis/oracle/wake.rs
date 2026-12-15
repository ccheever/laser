use exact_plan::*;
use exact_plan_kernel_helpers::activation::wake;
fn main() {
    let mut p = Plan::default();
    p.strings.push("exactViewport");
    p.strings.push("width");
    p.fields.push(FieldsRow {
        name: StrId(1),
        ty: TypesId(1),
    });
    p.types.push(TypesRow {
        kind: TypeKind::Record,
        elem: None,
        name: StrId(0),
        fields: FieldsRange { start: 0, len: 1 },
    });
    p.types.push(TypesRow {
        kind: TypeKind::Number,
        elem: None,
        name: StrId(0),
        fields: Default::default(),
    });
    p.resources.push(ResourcesRow {
        name: StrId(0),
        source: StrId(0),
        args: Default::default(),
        context: 0,
        ty: TypesId(0),
        initial: Default::default(),
        initial_args: Default::default(),
        reader: false,
        placeholder: None,
        placeholder_value: Default::default(),
        each: Default::default(),
        transient: false,
        keep: false,
        gate: Default::default(),
    });
    p.code = [
        vec![8, 0, 0, 0, 0, 12, 0, 0, 0],
        640f64.to_le_bytes().to_vec(),
        vec![26, 40],
    ]
    .concat()
    .into();
    p.args.push(ArgsRow {
        expr: Code {
            offset: 0,
            len: u32::try_from(p.code.len()).unwrap(),
        },
    });
    let media = wake(&p).unwrap();
    assert_eq!(media.len(), 1);
    assert_eq!(media[0].query, "(width >= 640px)");
    assert!(!media[0].holds(&Default::default()));
}
