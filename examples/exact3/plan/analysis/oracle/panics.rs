// The debug oracle observes panic behavior without changing the reference.
// The highest two operation bits encode the corresponding K refusal class.
use exact_plan::*;
use exact_plan_analysis as a;
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn put(b: &mut Vec<u8>, s: &str) {
    b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    b.extend(s.as_bytes());
}
mod wire {
    include!("adapter/plan.rs");
}
mod facts {
    use super::a::viewport::*;
    include!("adapter/facts.rs");
}

fn refused<T>(file: &mut std::fs::File, op: u32, input: Vec<u8>, f: impl FnOnce() -> T) {
    assert!(
        catch_unwind(AssertUnwindSafe(f)).is_err(),
        "expected panic at operation {op}"
    );
    file.write_all(&op.to_le_bytes()).unwrap();
    file.write_all(&u32::try_from(input.len()).unwrap().to_le_bytes())
        .unwrap();
    file.write_all(&[0; 4]).unwrap();
    file.write_all(&input).unwrap();
}
const RANGE: u32 = 1 << 31;
const LIMIT: u32 = 1 << 30;
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let output = |name: &str| std::fs::File::create(format!("{name}.panic")).unwrap();
    let mut scans = output("scans");
    let mut values = output("values");
    let mut surface = output("surface");
    let mut reads = output("reads");
    let mut project = output("project");
    let mut viewport = output("viewport");
    let mut p = Plan::default();
    for i in [0, 1, u32::MAX] {
        refused(&mut scans, RANGE | 4, wire::pack(&p, i), || {
            a::press_writes_router_at(&p, NodesId(i))
        });
        refused(&mut scans, RANGE | 1, wire::pack(&p, i), || {
            a::tools::sends(&p, i as usize)
        });
        refused(&mut scans, RANGE | 2, wire::pack(&p, i), || {
            a::rows::repeated(&p, NodesId(i))
        });
        refused(&mut scans, RANGE | 3, wire::pack(&p, i), || {
            a::row_deps::row_dependencies(&p, RegionsId(i))
        });
        refused(&mut values, RANGE, wire::pack(&p, i), || {
            a::canvas_performance::validate(&p, TypesId(i))
        });
        refused(&mut values, RANGE | 3, wire::pack(&p, i), || {
            a::surface_record::keep_signature(&p, TypesId(i))
        });
        refused(&mut surface, RANGE | 3, wire::pack(&p, i), || {
            a::surface_record::answer(&p, &Default::default(), i as usize)
        });
        let mut bad = wire::pack(&p, i);
        bad.extend(b"[");
        refused(&mut surface, RANGE | 1, bad, || {
            a::surface_record::decode(&p, TypesId(i), Some("["))
        });
    }
    for k in a::viewport::FIELDS {
        let mut b = vec![0; 4];
        b.extend(k.as_bytes());
        refused(&mut project, RANGE | 1, b, || {
            a::viewport_reads::Reads::default().reads(k)
        });
    }
    for (x, y) in [(65536, 65536), (u32::MAX, 2), (65537, 4294901761)] {
        refused(
            &mut viewport,
            LIMIT | 10,
            facts::grid(0., 0., x, y, 0.),
            || a::viewport::even_segments(0., 0., x, y, 0.),
        );
    }
    p.strings.push(a::viewport::SOURCE);
    p.types.push(TypesRow {
        kind: TypeKind::Record,
        elem: None,
        name: StrId(0),
        fields: Default::default(),
    });
    p.resources.push(ResourcesRow {
        name: StrId(0),
        source: StrId(0),
        ty: TypesId(0),
        args: Default::default(),
        context: 0,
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
    let handlers = [HandlersId(0)];
    refused(
        &mut reads,
        RANGE | 1,
        wire::selected(&p, 0, &[], &handlers),
        || a::viewport_reads::Reads::of_codes(&p, &[], &handlers),
    );
    p.code = vec![7, 0, 0, 0, 0, 40].into();
    for c in [Code { offset: 0, len: 6 }, Code { offset: 2, len: 6 }] {
        refused(
            &mut reads,
            RANGE | 1,
            wire::selected(&p, 0, &[c], &[]),
            || a::viewport_reads::Reads::of_codes(&p, &[c], &[]),
        );
    }
}
