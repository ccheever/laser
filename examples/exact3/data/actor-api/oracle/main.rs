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
fn main() {
    harvest::cases();
    harvest::diagnostics();
    harvest::predicates();
    harvest::ordered_predicates();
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
