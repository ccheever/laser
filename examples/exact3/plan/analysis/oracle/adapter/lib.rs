use exact_plan::{NodesId, Plan, ResourcesRow, TypesId, Value};
include!("integratedabi/integrated.rs");

type Kernel = fn(u32, &[u8], &mut [u8], &mut [u32]) -> Result<u32, LaserError>;
fn next_capacity(cap: usize) -> Option<usize> {
    (cap < u32::MAX as usize).then(|| cap.saturating_mul(2).min(u32::MAX as usize))
}
#[test]
fn capacity_reaches_binding_limit() {
    assert_eq!(next_capacity(1 << 30), Some(1 << 31));
    assert_eq!(next_capacity(1 << 31), Some(u32::MAX as usize));
    assert_eq!(next_capacity(u32::MAX as usize), None);
}
fn call(f: Kernel, op: u32, s: &[u8]) -> Vec<u8> {
    assert!(
        pa_fits(u64::try_from(s.len()).unwrap()).unwrap(),
        "input exceeds portable length"
    );
    let mut cap = 128usize;
    loop {
        let mut d = vec![0; cap];
        let mut w = vec![0; cap];
        let n = f(op, s, &mut d, &mut w).expect("discard trapped analysis");
        CALLS.set(CALLS.get().wrapping_add(1));
        match n {
            4294967294 => panic!("invalid plan index or bound"),
            4294967293 => panic!("analysis exceeds portable capacity"),
            _ => {}
        }
        if n != u32::MAX {
            assert!(n as usize <= cap);
            d.truncate(n as usize);
            #[cfg(pa_probe)]
            poison(op, &mut d);
            return d;
        }
        cap = next_capacity(cap).expect("analysis exceeds portable capacity");
    }
}
// The ABI returns a typed result. Rebuilding the enum directly preserves
// deep defaults and non-finite fields without applying wire input policy.
fn unpack(s: &mut &[u8]) -> Value {
    let tag = s[0];
    *s = &s[1..];
    match tag {
        0 => {
            let v = f64::from_bits(bits(s));
            *s = &s[8..];
            Value::Number(v)
        }
        1 => {
            let v = s[0] != 0;
            *s = &s[1..];
            Value::Bool(v)
        }
        2 => Value::str(std::str::from_utf8(get(s)).unwrap()),
        3 => Value::Unit,
        4 => Value::NONE,
        5 => Value::some(unpack(s)),
        6 | 7 => {
            let n = word(s);
            *s = &s[4..];
            let children = (0..n).map(|_| unpack(s)).collect();
            if tag == 6 {
                Value::list(children)
            } else {
                Value::record(children)
            }
        }
        _ => unreachable!(),
    }
}
fn value(mut s: &[u8]) -> Option<Value> {
    if s.is_empty() {
        return None;
    }
    let v = unpack(&mut s);
    assert!(s.is_empty());
    Some(v)
}
fn keyword(s: &[u8], words: &[&'static str]) -> &'static str {
    let v = value(s).unwrap();
    words
        .iter()
        .copied()
        .find(|x| Some(*x) == v.as_str())
        .unwrap()
}
fn read_word(b: &[u8]) -> u32 {
    u32::from_le_bytes(b[..4].try_into().unwrap())
}
fn word(b: &[u8]) -> usize {
    read_word(b) as usize
}
fn bits(b: &[u8]) -> u64 {
    u64::from_le_bytes(b[..8].try_into().unwrap())
}
fn get<'a>(b: &mut &'a [u8]) -> &'a [u8] {
    let n = word(b);
    let v = &b[4..4 + n];
    *b = &b[n + 4..];
    v
}
fn string(b: &mut &[u8]) -> String {
    std::str::from_utf8(get(b)).unwrap().into()
}
fn put(b: &mut Vec<u8>, s: &str) {
    b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    b.extend(s.as_bytes())
}
pub mod canvas_performance;
pub mod delivery;
pub mod device;
pub mod page;
pub mod row_deps;
pub mod surface_record;
pub mod viewport;
pub mod viewport_reads;
mod wire;
pub mod tools {
    include!("tool_wire.rs");
    pub fn check(json: &Json, t: &Shape, path: &str) -> Result<(), String> {
        let b = super::call(super::pa_check, 0, &pack(json, t, path));
        if b.is_empty() {
            Ok(())
        } else {
            Err(String::from_utf8(b).unwrap())
        }
    }
    pub fn sends(p: &exact_plan::Plan, i: usize) -> bool {
        super::call(
            super::pa_scans,
            1,
            &super::wire::pack(p, i.try_into().unwrap()),
        )[0] != 0
    }
    include!("test_tools.rs");
}
pub mod rows {
    pub fn repeated(p: &exact_plan::Plan, i: exact_plan::NodesId) -> bool {
        super::call(super::pa_scans, 2, &super::wire::pack(p, i.0))[0] != 0
    }
}
pub mod orientation {
    include!("orientation_rom.rs");
    pub fn types(word: &str) -> Option<u8> {
        std::num::NonZeroU8::new(super::call(super::pa_values, 6, word.as_bytes())[0])
            .map(|v| v.get())
    }
}
pub mod midi {
    include!("midi_rom.rs");
}
pub mod transport {
    include!("transport_rom.rs");
}
include!("timer_rom.rs");
pub fn press_writes_router(p: &Plan) -> bool {
    call(pa_scans, 0, &wire::pack(p, !0))[0] != 0
}
pub fn press_writes_router_at(p: &Plan, i: NodesId) -> Option<bool> {
    [Some(false), Some(true), None][call(pa_scans, 4, &wire::pack(p, i.0))[0] as usize]
}
pub fn type_zero(p: &Plan, t: TypesId) -> Option<Value> {
    value(&call(pa_values, 1, &wire::pack(p, t.0)))
}
pub fn resource_placeholder(
    p: &Plan,
    r: &ResourcesRow,
    v: &[Option<Value>],
    flag: bool,
) -> Option<Value> {
    value(&call(pa_values, 2, &wire::placeholder(p, r, v, flag)))
}
