use super::*;
use a::{canvas_performance as canvas, surface_record as surface};
use exact_plan::*;
use wire::pack;
pub fn resource() -> ResourcesRow {
    ResourcesRow {
        name: StrId(0),
        source: StrId(0),
        args: Default::default(),
        context: 0,
        ty: TypesId(6),
        initial: Default::default(),
        initial_args: Default::default(),
        reader: false,
        placeholder: None,
        placeholder_value: Default::default(),
        each: Default::default(),
        transient: false,
        keep: false,
        gate: Default::default(),
    }
}
pub fn sample() -> Plan {
    let mut p = Plan::default();
    for s in [
        "T",
        "fps",
        "idle",
        "quality",
        "items",
        "presented",
        "exactViewport",
        "width",
        "pointer",
        "prefersReducedMotion",
        "accessibilityTextSize",
        "surface",
    ] {
        p.strings.push(s)
    }
    for kind in [
        TypeKind::Number,
        TypeKind::Bool,
        TypeKind::String,
        TypeKind::Unit,
        TypeKind::Option,
        TypeKind::List,
        TypeKind::Record,
    ] {
        p.types.push(TypesRow {
            kind,
            name: StrId(0),
            fields: Default::default(),
            elem: matches!(kind, TypeKind::Option | TypeKind::List).then_some(TypesId(0)),
        })
    }
    for (name, ty) in [(1, 4), (2, 1), (3, 2), (4, 5), (5, 1)] {
        p.fields.push(FieldsRow {
            name: StrId(name),
            ty: TypesId(ty),
        })
    }
    p.types[6].fields = FieldsRange { start: 0, len: 5 };
    let expr = scans::code(&mut p, &[2, 11, 0, 0, 0, 40]);
    p.args.push(ArgsRow { expr });
    p.resources.push(ResourcesRow {
        args: ArgsRange { start: 0, len: 1 },
        ..resource()
    });
    p
}
pub fn harvest() {
    let mut f = Cases::new("values");
    f.case(8, [], (canvas::MAX_BYTES as u64).to_le_bytes());
    f.case(7, [], (a::TIMER_FIRE_LIMIT as u32).to_le_bytes());
    for x in a::orientation::WORDS
        .into_iter()
        .chain(["?", "", "Portrait"])
    {
        f.case(6, x, [a::orientation::types(x).unwrap_or(0)])
    }
    for size in [0u64, 16777217, u64::MAX] {
        f.case(5, size.to_le_bytes(), surface::oversize(size as usize))
    }
    let mut p = sample();
    for i in 0..8 {
        f.case(1, pack(&p, i), value(a::type_zero(&p, TypesId(i))));
        if i < 7 {
            f.case(
                3,
                pack(&p, i),
                value(surface::keep_signature(&p, TypesId(i))),
            );
            f.case(
                0,
                pack(&p, i),
                canvas::validate(&p, TypesId(i)).err().unwrap_or_default(),
            );
        }
    }

    for (ty, start, len) in [(2, 1, 2), (6, 4, 2), (6, 7, 0)] {
        let mut p = sample();
        p.types[ty].fields = FieldsRange { start, len };
        let id = u32::try_from(ty).unwrap();
        f.case(1, pack(&p, id), value(a::type_zero(&p, TypesId(id))));
    }
    {
        let mut p = sample();
        p.types[6].fields = FieldsRange { start: 1, len: 2 };
        p.fields[1].ty = TypesId(4);
        p.fields[1].name = StrId(1);
        p.fields[2].name = StrId(0);
        f.case(
            0,
            pack(&p, 6),
            canvas::validate(&p, TypesId(6)).err().unwrap_or_default(),
        );
    }
    for n in [0, 1, 2] {
        let r = ResourcesRow {
            args: ArgsRange { start: 0, len: n },
            ..resource()
        };
        let mut b = pack(&p, 0);
        wire::resource(&mut b, &r);
        f.case(
            4,
            b,
            surface::surface_name(&p, &r)
                .map_or(!0, |x| {
                    u32::try_from(p.strings.iter().position(|v| v == x).unwrap()).unwrap()
                })
                .to_le_bytes(),
        )
    }
    for body in [
        vec![2, 0, 0, 0, 0],
        vec![2, 0, 0, 0, 0, 39],
        vec![8, 0, 0, 0, 0, 40],
        vec![2, 0, 0, 0, 0, 40, 40],
    ] {
        let row = ResourcesRow {
            args: ArgsRange { start: 0, len: 1 },
            ..resource()
        };
        p.args[0].expr = scans::code(&mut p, &body);
        let mut b = pack(&p, 0);
        wire::resource(&mut b, &row);
        assert!(surface::surface_name(&p, &row).is_none());
        f.case(4, b, u32::MAX.to_le_bytes());
    }
    let mut r = resource();
    let vals = [Some(Value::str("ready")), None];
    for data in [
        vec![],
        Value::record(vec![Value::Number(1.)]).to_bytes(),
        Value::Number(0.).to_bytes(),
        vec![255],
        vec![0],
        vec![1],
        vec![5],
        vec![6],
        vec![7, 1, 0, 0, 0],
        vec![6, 0, 0, 0, 0],
        vec![6, 1, 0, 0, 0, 5],
        vec![2, 3, 0, 0, 0, 1],
        [vec![5; 64], vec![3]].concat(),
        [vec![5; 65], vec![3]].concat(),
        [vec![0], f64::INFINITY.to_le_bytes().to_vec()].concat(),
        vec![1, 255],
        vec![1, 1, 0],
        vec![2, 1, 0, 0, 0, 255],
        Value::list(vec![Value::some(Value::Number(12.)), Value::str("hi")]).to_bytes(),
    ] {
        p.data = data.into();
        r.placeholder_value = Bytes {
            offset: 0,
            len: u32::try_from(p.data.len()).unwrap(),
        };
        for id in [None, Some(0), Some(1), Some(2)] {
            r.placeholder = id.map(ResourcesId);
            for flag in [true, false] {
                f.case(
                    2,
                    wire::placeholder(&p, &r, &vals, flag),
                    value(a::resource_placeholder(&p, &r, &vals, flag)),
                );
            }
        }
    }
    p.types[6].fields.len = 1;
    for name in canvas::NUMBERS
        .iter()
        .chain(canvas::STRINGS)
        .copied()
        .chain(["idle", "other"])
    {
        p.fields[0].name = StrId(u32::try_from(p.strings.iter().len()).unwrap());
        p.strings.push(name);
        for id in [None, Some(0), Some(1), Some(2)] {
            p.types[4].elem = id.map(TypesId);
            f.case(
                0,
                pack(&p, 6),
                canvas::validate(&p, TypesId(6)).err().unwrap_or_default(),
            )
        }
    }
    p.types[4].elem = Some(TypesId(4));
    f.case(
        3,
        pack(&p, 4),
        value(surface::keep_signature(&p, TypesId(4))),
    );
    let mut p = sample();
    p.fields[0].ty = TypesId(6);
    p.types[6].fields.len = 1;
    f.case(
        3,
        pack(&p, 6),
        value(surface::keep_signature(&p, TypesId(6))),
    );
    for i in 0..32 {
        p.types.push(TypesRow {
            kind: TypeKind::Option,
            elem: Some(if i == 0 { TypesId(0) } else { TypesId(6 + i) }),
            fields: Default::default(),
            name: StrId(0),
        });
    }
    f.case(
        3,
        pack(&p, 38),
        value(surface::keep_signature(&p, TypesId(38))),
    );
}
