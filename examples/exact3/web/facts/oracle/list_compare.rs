use webfacts_api as bindings;
use crate::list_maximum as original;
use exact_plan::{builder::PlanBuilder, TypeKind, Value};
use std::num::NonZeroU32;

pub fn compare(count: u32) {
    let mut b = PlanBuilder::new(0, 0);
    let flag = b.primitive(TypeKind::Bool);
    let bounded = b.list_with_maximum(flag, NonZeroU32::new(u32::MAX));
    let optional = b.option(bounded);
    let rec = b.record("Box", &[("a", optional), ("b", bounded)]);
    let outer = b.list_with_maximum(rec, NonZeroU32::new(7));
    let init = b.constant(&Value::Bool(true));
    b.slot("x", flag, init);
    b.slot("y", outer, init);
    let p = crate::plan::Plan::new(b.plan());
    let mut types = vec![];
    for (i, t) in p.types.iter().enumerate() {
        let tag = match t.kind {
            TypeKind::List => 1,
            TypeKind::Option => 2,
            TypeKind::Record => 3,
            _ => 0,
        };
        types.extend([
            tag,
            t.elem.map_or(u32::MAX, |id| id.0),
            t.fields.start,
            t.fields.len,
            p.list_maximum(exact_plan::TypesId(i as u32))
                .map_or(0, NonZeroU32::get),
        ]);
    }
    let fields = [optional.0, 0, 1, bounded.0, 1, 1];
    let mut state = 0x9caad5d7134213_u64;
    let mut dst = [0u8; 2048];
    let mut demanded = [0u8; 1];
    let tokens = [
        "",
        "\0",
        "\u{0007}",
        "\u{0008}",
        "\u{001f}",
        "\t",
        "\n",
        "\"",
        "\\",
        "-->",
        "<!--",
        "</script>",
        "\u{2028}",
        "\u{2029}",
        "α",
        "🙂",
    ];
    let mut refusals = 0;
    for i in 0..count {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let ty = [flag, bounded, optional, rec, outer][state as usize % 5];
        let value = format!("v[{i}]");
        let path = format!(
            "a{}{}{}",
            tokens[(state >> 8) as usize % 16],
            i,
            tokens[(state >> 32) as usize % 16]
        );
        p.facts.list_maximum.set(false);
        let mode = i % 5;
        let expected = match mode {
            0 => original::limit(&p, ty, &value, None),
            1 => original::limit(&p, ty, &value, Some(&path)),
            2 => original::write(&p, ty, value.clone(), &path),
            3 => original::admit(&p, ty, value.clone(), &path),
            _ => original::without_carrier(&p, ty, &path, &value),
        };
        demanded[0] = 0;
        let short = i % 17 == 0;
        let size = expected.len() - usize::from(short);
        let got = bindings::web_list_maximum(
            mode,
            ty.0,
            &types,
            &fields,
            b"ab",
            value.as_bytes(),
            path.as_bytes(),
            &mut demanded,
            &mut dst[..size],
        )
        .unwrap();
        if short {
            refusals += 1;
            assert_eq!(
                (got, demanded[0]),
                (-1, 0),
                "short {i} {path:?} {ty:?} {expected:?}"
            );
        } else {
            assert_eq!(
                got,
                expected.len() as i64,
                "case {i} {path:?} {ty:?} {expected:?}"
            );
            assert_eq!(
                &dst[..size],
                expected.as_bytes(),
                "case {i} {path:?} {ty:?}"
            );
            assert_eq!(demanded[0], p.facts.list_maximum.get() as u8, "case {i}");
        }
    }
    println!("{} {refusals}", count - refusals);
}
