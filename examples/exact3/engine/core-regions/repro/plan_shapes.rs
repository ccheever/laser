// Run as an example in a disposable copy of the pinned exact-core-regions.
use exact_js_value::{PlanShapes, Shape};
use exact_plan::{FieldsRange, FieldsRow, Plan, StrId, TypeKind, TypesId, TypesRow};

fn main() {
    let mut p = Plan::default();
    p.strings.push("x");
    for _ in 0..2 {
        p.fields.push(FieldsRow { name: StrId(0), ty: TypesId(0) });
    }
    p.types.push(TypesRow {
        kind: TypeKind::Number,
        elem: None,
        fields: Default::default(),
        name: StrId(0),
    });
    p.types.push(TypesRow {
        kind: TypeKind::Record,
        elem: None,
        fields: FieldsRange { start: 0, len: 2 },
        name: StrId(0),
    });
    p.types.push(TypesRow {
        kind: TypeKind::Option,
        elem: Some(TypesId(1)),
        fields: Default::default(),
        name: StrId(0),
    });
    let Shape::Record(fields) = PlanShapes::new(&p).shape(TypesId(1)).unwrap() else {
        panic!("expected a record");
    };
    assert_eq!(fields.len(), 2);
    assert!(fields.iter().all(|(name, _)| name == "x"));
    p.fields[1].name = StrId(1);
    assert!(PlanShapes::new(&p).shape(TypesId(2)).is_err());
    p.fields[1].name = StrId(0);
    p.fields[1].ty = TypesId(2);
    assert!(PlanShapes::new(&p).shape(TypesId(2)).is_err());
    println!("Kept duplicate names, rejected out-of-range name and cycle under option");
}
