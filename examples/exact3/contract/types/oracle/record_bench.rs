use contract_syntax::parse;
use std::fmt::Write;
use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");
include!(env!("CT_WIDE_SOURCE"));
macro_rules! wide {
    ($lib:ident,$file:expr)=>{{
        let checked=$lib::check($file,|_|false).unwrap();
        let [c]=checked.types.components.as_slice() else {panic!()};
        assert_eq!(c.name,"App");
        assert_eq!(c.slots.len(),1);
        assert_eq!(c.derives.len(),1);
        assert!(matches!(&c.slots[0],$lib::Ty::Record(s) if s=="Wide"));
        assert!(matches!(&c.derives[0],$lib::Ty::Record(s) if s=="Wide"));
        black_box(checked);
    }}
}
macro_rules! queries {
    ($lib:ident,$s:expr,$q:expr) => {{
        for (i, name) in $q.iter().enumerate().rev() {
            let (pos, t) = $s.field("Wide", black_box(name)).unwrap();
            assert_eq!(pos, i);
            assert_eq!(t, &$lib::Ty::Number);
        }
        assert!($s.field("Wide", black_box("absent")).is_none());
    }};
}
fn main() {
    let file = parse(&wide_record_source(128, "")).unwrap();
    let a = contract_types::check(&file, |_| false).unwrap();
    let b = adapted_types::check(&file, |_| false).unwrap();
    assert_eq!(
        format!("{:?}", a.types.components),
        format!("{:?}", b.types.components)
    );
    assert_eq!(
        format!("{:?}", a.types.shapes.map),
        format!("{:?}", b.types.shapes.map)
    );
    let names = (0..128).map(|i| format!("f{i}")).collect::<Vec<_>>();
    let find = std::env::args().nth(1).is_some();
    let label = if find { "probe" } else { "construction" };
    let stock = || {
        if find {
            queries!(contract_types, a.types.shapes, names)
        } else {
            wide!(contract_types, &file)
        }
    };
    let candidate = || {
        if find {
            queries!(adapted_types, b.types.shapes, names)
        } else {
            wide!(adapted_types, &file)
        }
    };
    let arms: [&dyn Fn(); 3] = [&stock, &stock, &candidate];
    for f in arms {
        f();
    }
    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut times = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for _ in 0..if cfg!(trace) { 1 } else { 32 } {
                f();
            }
            times[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "{label} arm {at} allocations {} bytes {} per batch",
                    after.0 - before.0,
                    after.1 - before.1
                );
            }
        }
        if i >= 3 {
            println!("{} {} {}", times[0], times[1], times[2]);
        }
    }
}
