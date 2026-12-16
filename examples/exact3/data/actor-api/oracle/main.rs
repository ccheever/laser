use exact_data_actor_api::*;
use StrictState::*;

fn words(s: &StrictState) -> [u64; 4] {
    let (tag, id, attempt, prepared) = match *s {
        AcceptedIntent {
            op_id,
            preconnect_prepared,
        } => (0, op_id, 0, preconnect_prepared as u64),
        StrictCommitted { op_id, attempt_id } => (1, op_id, attempt_id, 0),
        ExternalAuthorized { op_id, attempt_id } => (2, op_id, attempt_id, 0),
        RevertedDefiniteRefusal { op_id } => (3, op_id, 0, 0),
        UnknownStoreCommit { op_id } => (4, op_id, 0, 0),
        UnknownExternalAttempt { op_id, attempt_id } => (5, op_id, attempt_id, 0),
        Settled { op_id } => (6, op_id, 0, 0),
    };
    [tag, id.0, attempt, prepared]
}
// UTF-8 validity of every lead byte under nineteen continuation patterns,
// taken from Rust's std::str::from_utf8. It puts a vector on each side of
// every lead and continuation bound of wire_valid (base_validate).
fn utf8_vectors() {
    let tails: [&[u8]; 19] = [
        &[], &[0x80], &[0x80, 0x80], &[0x80, 0x80, 0x80], &[0xbf, 0xbf, 0xbf],
        &[0x41], &[0x80, 0x41], &[0x80, 0x7f], &[0x80, 0xc0],
        &[0x90, 0x80, 0x80], &[0xa0, 0x80, 0x80], &[0x9f, 0xbf, 0xbf], &[0x8f, 0xbf, 0xbf],
        &[0x80, 0x80, 0x41], &[0x80, 0x41, 0x80], &[0x41, 0x80, 0x80], &[0x80, 0x80, 0x7f],
        &[0x80, 0x80, 0xc0], &[0x80, 0xc0, 0x80],
    ];
    for group in 0..16u32 {
        println!("pub fn test_actor_utf8_lead_{group}() -> bool:\n\tfacets no_gc");
        for lead in group * 16..group * 16 + 16 {
            for tail in tails {
                let mut bytes = vec![lead as u8];
                bytes.extend_from_slice(tail);
                let text: String = bytes.iter().map(|b| format!("\\x{b:02x}")).collect();
                let ok = std::str::from_utf8(&bytes).is_ok();
                let n = bytes.len();
                println!("\tif wire_valid(s: b\"{text}\", start: 0, n: {n})!={ok}: return false");
                // The same bytes after one ASCII byte, read from offset 1.
                println!("\tif wire_valid(s: b\"a{text}\", start: 1, n: {n})!={ok}: return false");
            }
        }
        println!("\treturn true\n");
    }
}

// wire_check field 3 against Rust `DecodeBudget::check_alloc`
// (engine/wire/src/budget.rs), on each side of K's 2^58 guard where
// Rust's `remaining * 64` saturates, and of each resulting cap.
fn budget_vectors() {
    println!("pub fn test_actor_alloc_bound() -> bool:\n\tfacets no_gc");
    let edge = 1u64 << 58;
    let mut n = 0;
    for remaining in [0, 1, edge - 2, edge - 1, edge, edge + 1, u64::MAX / 64, u64::MAX] {
        for limit in [0, 64, 16_777_216, (edge - 1) * 64 - 1, (edge - 1) * 64, (edge - 1) * 64 + 1, u64::MAX] {
            let budget = exact_engine_wire::DecodeBudget {
                max_alloc_bytes: limit as usize,
                ..Default::default()
            };
            let cap = limit.min(remaining.saturating_mul(64));
            for value in [cap.saturating_sub(1), cap, cap.saturating_add(1)] {
                let (code, at) = match budget.check_alloc(value as usize, remaining as usize) {
                    Ok(()) => (0, 0),
                    Err(e) => {
                        assert_eq!(e.field, "max_alloc_bytes");
                        assert_eq!(e.value as u64, value);
                        (3, e.limit as u64)
                    }
                };
                let v = if code == 0 { 0 } else { value };
                n += 1;
                println!("\tlet r{n}=wire_check(field: 3, value: {value}, remaining: {remaining}, limit: {limit})\n\tif r{n}.code!={code} or r{n}.value!={v} or r{n}.limit!={at}: return false");
            }
        }
    }
    println!("\treturn true\n");
}

fn main() {
    utf8_vectors();
    budget_vectors();
    harvest::cases();
    harvest::diagnostics();
    harvest::predicates();
    harvest::ordered_predicates();
    // begin replaces every state word, whatever the slots held before.
    println!("pub fn test_actor_strict_begin() -> bool:\n\tfacets no_gc\n\tvar s: FixedArray[u64, 4]=fixed_new()");
    for op in [5u64, 0, u64::MAX] {
        let [a, b, c, d] = words(&StrictState::begin(DurableOpId(op)));
        println!("\ts[0]=6\n\ts[1]=9\n\ts[2]=9\n\ts[3]=9");
        println!("\tif actor_strict(edit s: s.as_mut_slice(), event: 0, arg: {op})!=0: return false");
        println!("\tif s[0]!={a} or s[1]!={b} or s[2]!={c} or s[3]!={d}: return false");
    }
    println!("\treturn true\n");
    // A new door reports Rust's default cursor limit.
    println!("pub fn test_actor_default_cursors() -> bool:\n\tfacets no_gc, fuel\n\tvar m: FixedArray[u64, 24]=fixed_new()\n\tvar q: FixedArray[u64, 22]=fixed_new()");
    println!("\tif actor_door(edit m: m.as_mut_slice(), edit q: q.as_mut_slice(), account: b\"\", key: b\"\", payload: b\"\")!=0: return false");
    println!("\treturn q[7]=={}\n", DEFAULT_MAX_ORDERING_CURSORS);
    let mut seed = 91u64;
    for op in [1, 0, u64::MAX] {
        let id = DurableOpId(op);
        let first = StrictState::begin(id);
        let committed = first.clone().on_store_commit_ok(1).unwrap();
        let auth = committed.clone().authorize_external_attempt().unwrap();
        let variants = [
            first.clone(),
            first.clone().prepare_preconnect().unwrap(),
            committed,
            auth.clone(),
            first.clone().on_store_definite_refusal().unwrap(),
            first.on_store_indeterminate_failure().unwrap(),
            auth.clone().on_external_ack_lost().unwrap(),
            auth.on_external_settled().unwrap(),
        ];
        for (i, s) in variants.iter().enumerate() {
            println!("pub fn test_actor_strict_{op}_{i}() -> bool:\n\tfacets no_gc\n\tvar s: FixedArray[u64, 4]=fixed_new()");
            for event in 0..=12 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let arg = if event == 0 {
                    op
                } else if op == 1 {
                    if event == 2 {
                        1
                    } else {
                        2
                    }
                } else {
                    seed
                };
                let v = s.clone();
                let result = match event {
                    0 => Ok(StrictState::begin(id)),
                    1 => v.prepare_preconnect(),
                    2 => v.on_store_commit_ok(arg),
                    3 => v.on_store_definite_refusal(),
                    4 => v.on_store_indeterminate_failure(),
                    5 => v.authorize_external_attempt(),
                    6 => v.on_external_ack_lost(),
                    7 => v.on_external_settled(),
                    8 => v.reconcile_store_committed(arg),
                    9 => v.reconcile_settled(),
                    10 => v.reconcile_retry_committed(arg),
                    11 => v.reconcile_reverted(),
                    _ => Ok(v),
                };
                let code = if event == 12 {
                    s.can_send_request_bytes() as u32
                } else if result.is_err() {
                    event
                } else {
                    0
                };
                for (j, w) in words(s).iter().enumerate() {
                    println!("\ts[{j}]={w}");
                }
                println!("\tif actor_strict(edit s: s.as_mut_slice(), event: {event}, arg: {arg})!={code}: return false");
                let [t, o, a, p] = words(result.as_ref().unwrap_or(s));
                println!("\tif s[0]!={t} or s[1]!={o} or s[2]!={a} or s[3]!={p}: return false");
            }
            println!("\treturn true");
        }
    }
}
mod harvest;
