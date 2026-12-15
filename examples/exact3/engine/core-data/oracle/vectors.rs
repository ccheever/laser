use exact_core_data::polls::{Entry, Samples};
use exact_plan::{TypesId, Value};

fn clocks() {
    let max = 9_007_199_254_740_991.0;
    let mut cases = vec![
        (10., 10., 10.),
        (10., 10., 20.),
        (10., 10., 35.),
        (10., 10., 40.),
        (0., 1e-4, max),
        (0., 1e-4, 1.7e12),
        (0., 1., 1.7e12),
        (0., 1e-10, max),
        (0.5, 0.5, max),
        (f64::MAX, f64::MAX, f64::MAX),
        (0., f64::from_bits(1), 0.),
        (0.1, 0.2, 0.3),
        (4., 0., 5.),
        (0., 3.5953862697246305e307, 1.7976931348623151e308),
        (-3041., 3.6002440141717165e-10, 1645029.6038129276),
        (140737488355328., 0.1, 140737488360987.6),
        (16., 0.1, 1211236485656503.5),
        (9007199254740992., 0.4185442832329791, 9007199254781654.),
        (0., 1., f64::NEG_INFINITY),
        (0., 1., f64::NAN),
        (2., -1., 10.),
        (0., -0.9111505480903207, 2.1235974816989245e18),
        (f64::MAX * 0.5, f64::MAX * 0.4, f64::MAX),
    ];
    let mut seed = 41u32;
    for _ in 0..20 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push((
            (seed % 32) as f64,
            (seed % 113 + 1) as f64 / 17.,
            (seed >> 8) as f64,
        ));
    }
    for (i, (a, p, c)) in cases.into_iter().enumerate() {
        let mut s = Samples {
            entries: vec![Entry {
                resource: 0,
                ty: TypesId(0),
                period: p,
                next_ms: p,
                seq: 0,
                marker: None,
                value: Value::NONE,
            }],
        };
        s.reschedule_live(0, a, c, c);
        println!("pub fn test_cd_clock_{i}() -> bool:\n\treturn cd_beat_after(start: {}, period: {}, cutoff: {})=={}",a.to_bits(),p.to_bits(),c.to_bits(),s.entries[0].next_ms.to_bits());
    }
}

include!(concat!(env!("CD_HARNESS"), "/values.rs"));
include!(concat!(env!("CD_HARNESS"), "/samples.rs"));
include!(concat!(env!("CD_HARNESS"), "/kept.rs"));
include!(concat!(env!("CD_HARNESS"), "/surface.rs"));
include!(concat!(env!("CD_HARNESS"), "/facts.rs"));
fn main() {
    clocks();
    values();
    samples();
    folds();
    kept_cases();
    facts();
    questions();
    declarations();
    surfaces();
    selectors();
    activities();
    images();
    sorted_store();
}
