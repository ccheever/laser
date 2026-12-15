use exact_module_doubles::*;
mod emit;
fn main() {
    cases::run();
    for binding in [Binding::Double, Binding::Fixture, Binding::Real] {
        snapshot(DoorSnapshot {
            package_id: "com.λ".into(),
            provider: "de\"fault".into(),
            binding,
            session_state: json!({"x":[true,1]}),
            durable_state: json!(null),
            pending_requests: BTreeSet::from([3, 10, u64::MAX]),
            pending_wakes: BTreeMap::from([(2, 4), (11, 0)]),
            stream_positions: BTreeMap::from([("".into(), 0), ("z".into(), 77)]),
            pending_gaps: BTreeMap::from([("\n".into(), 1)]),
            active_callbacks: vec![(33, "a\"b".into(), 1), (999, "雪".into(), u64::MAX)],
        });
    }
    defaults();
    wakes(&BTreeMap::from([(1, 30), (2, 3), (4, 3), (7, 31)]), 30);
    let _ = traces(
        &[
            DoorTraceEvent::BusyEnded { token: 4 },
            DoorTraceEvent::CallCancelled { request_id: 3 },
            DoorTraceEvent::SessionDestroyed { session_id: 2 },
        ],
        &[],
    );
    let mut seed = 195u32;
    for i in 0..14 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = if i < 5 { i } else { seed as usize % 7 };
        let bound = if i < 5 {
            MAX_REORDER
        } else {
            (seed >> 8) as usize % 7
        };
        let items: Vec<u32> = (0..u32::try_from(n).unwrap()).collect();
        let rows = bounded_reorder_schedules(&items, bound);
        let data: Vec<_> = rows
            .into_iter()
            .flat_map(|row| std::iter::once(u32::try_from(row.len()).unwrap()).chain(row))
            .collect();
        let size = data.len();
        println!("pub fn test_schedule_{i}() -> bool:\n  var dst: FixedArray[u32, {size}]=fixed_new()\n  let n=db_bounded_reorder_schedules(n: {n}, bound: {bound}, checked: true, edit dst: dst.as_mut_slice())\n  if n!={size}: return false");
        for (j, v) in data.iter().enumerate() {
            println!("  if dst[{j}]!={v}: return false");
        }
        println!("  return true");
    }
}
mod cases;
mod packing;
use emit::{check, emit, lit};
use exact_module_door::{Binding, CallOrigin, DoorTraceEvent, ModuleDoor};
use exact_module_schema::{ModuleSchema, RecoveryKind, Target, TypeRef, ViewReplayPolicy};
use serde_json::{json, Value as Json};
use std::collections::{BTreeMap, BTreeSet};
fn snapshot(v: DoorSnapshot) -> Vec<u8> {
    let bytes = packing::snapshot(&v);
    let key = v.canonical_state_key();
    println!("pub fn test_hash_{}() -> bool:\n  var work: FixedArray[u8, {}]=fixed_new()\n  var dst: FixedArray[u8, 32]=fixed_new()\n  let n=db_hash(payload: {}, edit work: work.as_mut_slice(), edit dst: dst.as_mut_slice())\n  return n==32 and base_compare(a: dst.as_slice(), b: {})==0",u32::from_le_bytes(key[..4].try_into().unwrap()),serde_json::to_vec(&v).unwrap().len()+23,lit(bytes),lit(&key));
    key
}
fn traces(a: &[DoorTraceEvent], b: &[DoorTraceEvent]) -> Result<(), String> {
    for ev in a.iter().chain(b) {
        let (tag, body) = packing::event(ev);
        let r = normalize_door_trace(std::slice::from_ref(ev));
        let answer=match r.first(){
            Some(NormalizedDoorAction::CallAdmitted{package_id,operation,inherited_lease})=>json!({"CallAdmitted":{"package_id":package_id,"inherited_lease":inherited_lease,"operation":operation}}).to_string(),
            Some(NormalizedDoorAction::CallCompleted{package_id,operation})=>json!({"CallCompleted":{"package_id":package_id,"operation":operation}}).to_string(),
            Some(NormalizedDoorAction::ViewCommandRecorded{command_name})=>json!({"ViewCommandRecorded":{"command_name":command_name}}).to_string(),
            Some(NormalizedDoorAction::CallCancelled)=>json!("CallCancelled").to_string(),
            Some(NormalizedDoorAction::SessionDestroyed)=>json!("SessionDestroyed").to_string(),
            None=>String::new(),_=>unreachable!()
        };
        emit(
            "trace",
            format!(
                "db_normalize(tag: {tag}, s: {}, edit dst: dst.as_mut_slice())",
                lit(body)
            ),
            answer,
        );
    }
    let result = compare_door_traces(a, b);
    check(
        "parity",
        format!(
            "db_equal(a: {}, b: {})=={}",
            lit(format!("{:?}", normalize_door_trace(a))),
            lit(format!("{:?}", normalize_door_trace(b))),
            result.is_ok()
        ),
    );
    result
}
fn web(result: &str) {
    let s = cases::sample_schema();
    let payload: serde_json::Map<String, Json> = s
        .operations
        .iter()
        .map(|op| (op.name.clone(), default_value_for_type(&s, &op.result)))
        .collect();
    emit(
        "web",
        format!(
            "db_web(package: {}, payload: {}, edit dst: dst.as_mut_slice())",
            lit(s.package_id),
            lit(serde_json::to_vec(&payload).unwrap())
        ),
        result,
    );
}
fn wakes(map: &BTreeMap<u64, u64>, now: u64) {
    let mut due: Vec<_> = map
        .iter()
        .enumerate()
        .filter(|(_, (_, t))| **t <= now)
        .map(|(i, (id, t))| (*t, *id, i))
        .collect();
    due.sort();
    let n = map.len();
    println!("pub fn test_due_{n}() -> bool:\n  var ids: FixedArray[u64, {n}]=fixed_new()\n  var times: FixedArray[u64, {n}]=fixed_new()\n  var dst: FixedArray[u32, {n}]=fixed_new()");
    for (i, (id, t)) in map.iter().enumerate() {
        println!("  ids[{i}]={id}\n  times[{i}]={t}");
    }
    println!("  if db_due(ids: ids.as_slice(), times: times.as_slice(), now: {now}, edit dst: dst.as_mut_slice())!={}: return false",due.len());
    for (i, (_, _, index)) in due.iter().enumerate() {
        println!("  if dst[{i}]!={index}: return false");
    }
    println!("  return true");
}
fn purity<R: L1Reducer>(
    r: &R,
    schedule: &[(StepEnv, ReducerInput)],
    fork: usize,
) -> Result<(), String> {
    let result = verify_reducer_purity(r, schedule, fork);
    let ok = result.is_ok();
    check(
        "purity",
        format!(
            "db_purity(phase: 1, cursor: 1, length: {}, fork: {fork}, equal: {ok})=={}",
            schedule.len(),
            if ok { 0 } else { 6 }
        ),
    );
    result
}
fn replayed(r: bool) {
    check(
        "settled",
        format!(
            "db_next(tag: 8, phase: 0, available: true)=={}",
            if r { 12 } else { 13 }
        ),
    );
}
fn defaults() {
    let s = cases::sample_schema();
    let mut types: Vec<_> = s.operations.iter().map(|op| op.result.clone()).collect();
    types.extend([
        TypeRef::Unit,
        TypeRef::Int {
            min: None,
            max: None,
        },
        TypeRef::Float {
            min: None,
            max: None,
        },
        TypeRef::Float {
            min: Some(-1.5),
            max: None,
        },
        TypeRef::String { max_bytes: None },
        TypeRef::Named {
            name: "absent".into(),
        },
    ]);
    for (i, t) in types.iter().enumerate() {
        let decl = packing::declarations(&s, t);
        let answer = default_value_for_type(&s, t).to_string();
        println!("pub fn test_default_{i}() -> bool:\n  var stack: FixedArray[u32, 4]=fixed_new()\n  var dst: FixedArray[u8, {}]=fixed_new()\n  let n=db_default_value_for_type(s: {}, edit stack: stack.as_mut_slice(), edit dst: dst.as_mut_slice())\n  return n=={} and base_compare(a: dst.as_slice(), b: {})==0",answer.len(),lit(decl),answer.len(),lit(answer));
    }
    let mut l = L0Interpreter::new(s);
    l.set_stream_series(
        "ticks",
        vec![(10, json!(1)), (20, json!(2)), (30, json!(3))],
    );
    for (i, (a, b)) in [(10, 25), (10, 30), (0, 9), (20, 10)]
        .into_iter()
        .enumerate()
    {
        let result = l.drain_stream_samples("ticks", a, b);
        println!("pub fn test_samples_{i}() -> bool:\n  var times: FixedArray[u64, 3]=fixed_new()\n  times[0]=10\n  times[1]=20\n  times[2]=30\n  var dst: FixedArray[u32, 3]=fixed_new()\n  if db_stream(times: times.as_slice(), since: {a}, now: {b}, edit indices: dst.as_mut_slice())!={}: return false",result.len());
        for (j, v) in result.iter().enumerate() {
            println!("  if dst[{j}]!={}: return false", v.as_u64().unwrap() - 1);
        }
        println!("  return true");
    }
    let reached = BTreeSet::from(["aa".into(), "bb".into(), "cc".into(), "dd".into()]);
    let modeled = BTreeMap::from([
        ("aa".into(), ("1".into(), Binding::Double)),
        ("bb".into(), ("2".into(), Binding::Fixture)),
        ("dd".into(), ("3".into(), Binding::Real)),
    ]);
    let c = ProtocolCoverage::evaluate(&reached, &modeled);
    for ((p, v, b), answer) in [
        ("aa", "1", 1),
        ("bb", "2", 2),
        ("dd", "3", 3),
        ("cc", "", 0),
    ]
    .into_iter()
    .zip(c.receipt_lines())
    {
        emit(
            "line",
            format!(
                "db_line(pkg: {}, version: {}, binding: {b}, edit dst: dst.as_mut_slice())",
                lit(p),
                lit(v)
            ),
            answer,
        );
    }
    let mut a = vec![];
    let mut b = vec![];
    let mut flags = vec![c.coverage_complete as u8];
    for p in reached {
        packing::put(&mut a, &p);
        flags.push((!c.unmodeled_packages.contains(&p)) as u8);
    }
    for p in modeled.keys() {
        packing::put(&mut b, p);
    }
    emit(
        "coverage",
        format!(
            "db_coverage(reached: {}, modeled: {}, edit dst: dst.as_mut_slice())",
            lit(a),
            lit(b)
        ),
        flags,
    );
}
