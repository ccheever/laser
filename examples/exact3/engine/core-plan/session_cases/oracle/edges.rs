// The session oracle extracts these bodies and predicates from the Rust pin.
use exact_core_plan::{PAGINATED, STATEFUL, TIMERS, WINDOWS};
use exact_plan::{NodesId, Plan};

include!("region_reference.rs");
include!("effects_reference.rs");
include!("max_clock.rs");
include!("mount_gate.rs");
mod parent {
    use super::{NodesId, Plan};
    include!("parent_reference.rs");
}

type ActionError = ();
struct Time { now_ms: f64 }
struct Clock { now_ms: f64, state: Option<Time> }
include!("sampled.rs");

fn emit(op: &str, args: &[u64]) {
    println!("{op}\t{}", args.iter().map(u64::to_string).collect::<Vec<_>>().join(","));
}

fn main() {
    for mask in [0, 2, STATEFUL, !STATEFUL, u32::MAX] {
        for needs in [false, true] {
            emit("mount", &[mask.into(), needs.into(), active(mask, needs).into()]);
        }
    }
    for select in [0, WINDOWS, PAGINATED, WINDOWS | PAGINATED] {
        for bits in 0..64 {
            let [data, hit, local, windows, pages, questions] = [1,2,4,8,16,32].map(|n| bits & n != 0);
            let v = gate(select, data, hit, local, windows, pages, questions);
            emit("region", &[select.into(), data.into(), hit.into(), local.into(), windows.into(),
                              pages.into(), questions.into(), v.into()]);
        }
    }
    for bits in 0..16 {
        let [hit, outer, rows, program] = [1,2,4,8].map(|n| bits & n != 0);
        emit("render", &[hit.into(), outer.into(), rows.into(), program.into(),
                         render(hit, outer, rows, program).into()]);
    }
    for select in [TIMERS, !TIMERS] {
        for bits in 0..16 {
            let mut a = [0u64; 12];
            let data = bits & 1 != 0;
            for i in 0..3 { a[i] = (bits >> (i+1)) & 1; }
            let task = reference(select, data, &a).0;
            emit("prepare", &[select.into(), data.into(), a[0], a[1], a[2], task]);
        }
    }
    for bits in 0..8 {
        let mut a = [0u64; 12];
        for i in 0..3 { a[9+i] = (bits >> i) & 1; }
        emit("effects", &[a[9], a[10], a[11], reference(0, false, &a).3]);
    }
    for old in [0.0, -0.0, 1.0, MAX_CLOCK-1.] {
        for now in [None, Some(-0.), Some(0.), Some(-1.), Some(MAX_CLOCK-1.), Some(MAX_CLOCK),
                    Some(MAX_CLOCK+1.), Some(f64::NAN), Some(f64::INFINITY)] {
            for accepted in [false, true] {
                let mut s = Clock { now_ms: old, state: Some(Time { now_ms: old }) };
                let mut tentative = None;
                let result = s.sampled(now, (), |s| {
                    tentative = Some(s.state.as_ref().unwrap().now_ms.to_bits());
                    accepted.then_some(()).ok_or(())
                });
                assert_eq!(s.now_ms.to_bits(), s.state.unwrap().now_ms.to_bits());
                emit("sample", &[old.to_bits(), now.is_some().into(), now.unwrap_or_default().to_bits(),
                                 tentative.unwrap(), result.is_ok().into(), s.now_ms.to_bits()]);
            }
        }
    }
    for on in ["true", "false"] {
        let p = contract::compile(&include_str!("parent.contract").replace("virtualized=true", &format!("virtualized={on}"))).unwrap();
        let id = (0..p.nodes.len()).map(|i| NodesId(u32::try_from(i).unwrap())).find(|id| {
            p.node(*id).bindings.iter().any(|k| p.binding(k).id == exact_schema::PropId::Virtualized as u16)
        }).unwrap();
        let n = p.node(id);
        let answer = parent::windowed_parent::<WINDOWS>(&p, id);
        assert_eq!(answer, on == "true");
        // Repack the same bytes, keeping binding order. The selected span ends
        // at the exact pool limit, then one byte before it with trailing padding.
        let mut bytes = Vec::new();
        let mut row = vec![WINDOWS.into(), id.0.into(), answer.into(), n.node_type.into(), n.bindings.len.into()];
        let mut last = None;
        for bid in n.bindings.iter() {
            let b = p.binding(bid);
            row.push(((b.kind as u64) << 16) | u64::from(b.id));
            if b.id == exact_schema::PropId::Virtualized as u16 {
                last = Some((row.len(), p.code(b.expr)));
                row.push(0);
            } else {
                row.push((u64::from(u32::try_from(bytes.len()).unwrap()) << 32) | u64::from(b.expr.len));
                bytes.extend_from_slice(p.code(b.expr));
            }
        }
        let (slot, code) = last.unwrap();
        row[slot] = (u64::from(u32::try_from(bytes.len()).unwrap()) << 32) | u64::from(u32::try_from(code.len()).unwrap());
        bytes.extend_from_slice(code);
        row.extend(bytes.into_iter().map(u64::from));
        emit("parent", &row);
        row.push(0);
        emit("parent", &row);
    }
}
