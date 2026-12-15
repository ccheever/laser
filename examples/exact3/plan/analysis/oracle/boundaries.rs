// Inputs too large for literal Pilot replay, and edge cases that require
// observing Rust's materialized values. Link once to each implementation.
use exact_plan::*;
use exact_plan_analysis::{
    delivery, surface_record, type_zero, viewport::Viewport, viewport_reads::Reads,
};

fn main() {
    use exact_plan_analysis as a;
    macro_rules! rom {
        ($($path:path),+) => { $(println!("{} {:?}",stringify!($path),$path);)+ };
    }
    rom!(
        a::canvas_performance::MAX_BYTES,
        a::canvas_performance::SOURCE,
        a::canvas_performance::NUMBERS,
        a::canvas_performance::STRINGS,
        a::page::FIELDS,
        a::page::SOURCE,
        a::page::GPU_TIERS,
        a::page::NAVIGATION_TYPES,
        a::delivery::SOURCE,
        a::delivery::FIELDS,
        a::device::DEVICES,
        a::orientation::WORDS,
        a::orientation::ALL,
        a::orientation::ORIENTATIONS,
        a::midi::SOURCE,
        a::midi::FIELDS,
        a::midi::SENT_FIELDS,
        a::midi::PORT_FIELDS,
        a::transport::SOURCE,
        a::transport::FIELDS,
        a::TIMER_FIRE_LIMIT,
        a::surface_record::SOURCE,
        a::surface_record::HOST_FIELDS,
        a::surface_record::MAX_BYTES,
        a::viewport::SOURCE,
        a::viewport::FIELDS,
        a::viewport::Fold::FLAT,
        a::viewport::Preferences::NONE
    );
    println!(
        "page default {:?}",
        exact_plan_analysis::page::Page::default()
    );
    for cols in [1023, 1024, 1025, 2051] {
        let grid = exact_plan_analysis::viewport::even_segments(8192., 1., cols, 1, 0.).unwrap();
        println!(
            "grid {cols} {:?}",
            grid.iter()
                .map(|cell| cell.map(f64::to_bits))
                .collect::<Vec<_>>()
        );
    }
    let fold = exact_plan_analysis::viewport::Fold::default();
    println!("default fold {fold:?} {:?}", fold.validate());
    for bits in [0, 1, 128, 256, 512, 768, u32::MAX] {
        let page = exact_plan_analysis::page::Page::from_bits(bits);
        println!(
            "page {bits} {} {}",
            page.navigation_type(),
            page.visibility_state()
        );
    }
    let mut p = Plan::default();
    p.strings.push("T");
    p.types.push(TypesRow {
        kind: TypeKind::Record,
        fields: Default::default(),
        elem: None,
        name: StrId(0),
    });
    for n in [1048575, 1048576, 1048577] {
        let doc = r#"{"embedded":{"trust":"development"}}"#;
        let s = format!("{doc}{}", " ".repeat(n - doc.len()));
        println!("compat {n} {}", delivery::production(&s));
    }
    let limit = surface_record::MAX_BYTES;
    for n in [limit - 1, limit, limit + 1] {
        let doc = format!("{{}}{}", " ".repeat(n - 2));
        println!(
            "surface {n} {:?}",
            surface_record::decode(&p, TypesId(0), Some(&doc))
        );
    }
    let r = Reads::default();
    println!(
        "carrier {r:?} {:?} {:?}",
        Reads::of(&Plan::default()),
        delivery::BuildAuthority::PRODUCTION
    );
    let v = Viewport::default();
    println!(
        "empty {:?} {:?} {:?} {:?}",
        r.any(),
        r.key(&v),
        r.media(),
        r == Reads::of(&Plan::default())
    );
    for width in [f64::INFINITY, f64::NEG_INFINITY, -0.0] {
        println!("width {:?}", Viewport::sized(width, 1.).field("width"));
    }
    for i in 0..66 {
        p.fields.push(FieldsRow {
            name: StrId(0),
            ty: TypesId(i),
        });
        p.types.push(TypesRow {
            kind: TypeKind::Record,
            fields: FieldsRange { start: i, len: 1 },
            elem: None,
            name: StrId(0),
        });
    }
    println!("nested {:?}", type_zero(&p, TypesId(66)));
}
