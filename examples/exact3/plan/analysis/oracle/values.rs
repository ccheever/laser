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
                    p.strings.iter().position(|v| v == x).unwrap() as u32
                })
                .to_le_bytes(),
        )
    }
    let mut r = resource();
    let vals = [Some(Value::str("ready")), None];
    for data in [
        vec![],
        vec![255],
        vec![1, 255],
        vec![1, 1, 0],
        vec![2, 1, 0, 0, 0, 255],
        Value::list(vec![Value::some(Value::Number(12.)), Value::str("hi")]).to_bytes(),
    ] {
        p.data = data.into();
        r.placeholder_value = Bytes {
            offset: 0,
            len: p.data.len() as u32,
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
        p.fields[0].name = StrId(p.strings.iter().len() as u32);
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
}
