use super::*;
use std::io::Write;

#[test]
fn budget_vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_CAPSEC").unwrap()).unwrap();
    harvest_epochs(&mut f);
    for (i, max) in [0, 1, 4, 8, 12, 100, u64::MAX].into_iter().enumerate() {
        let concurrent = if max == u64::MAX { u32::MAX } else { u32::try_from(max).unwrap() };
        let spec = CarrierBudgetSpec {
            max_calls: Some(max),
            max_request_bytes: Some(max),
            max_response_bytes: Some(max),
            max_bytes_out: Some(max),
            max_concurrent: Some(concurrent),
        };
        let mut u = BudgetUsage::default();
        writeln!(
            f,
            "@export_abi
pub fn test_ibx_budget_{i}() -> bool:
	facets no_gc, fuel
	var usage: FixedArray[u64, 5]=fixed_new()
	var limits: FixedArray[u64, 5]=fixed_new()
	var debit: FixedArray[u64, 5]=fixed_new()
	for j in 0..<4:
		limits[j]={max}
	limits[4]={}",
            concurrent
        )
        .unwrap();
        for (idx, (calls, request_bytes, response_bytes, bytes_out, hold_concurrency)) in [
            (1, 0, 0, 0, true),
            (0, 1, 4, 3, true),
            (1, 3, 0, 0, false),
            (0, 0, 7, 0, false),
            (1, 2, 1, 2, true),
            (u64::MAX, 0, 0, 0, false),
            (1, 0, 0, 0, true),
        ]
        .into_iter()
        .enumerate()
        {
            if idx == 2 {
                u.reset_cumulative();
                writeln!(f,"\tif not ibx_turn_reset(edit usage: usage.as_mut_slice()): return false\n\tif usage[4]!={} or usage[0]!=0: return false",u.in_flight).unwrap();
            }
            let debit = BudgetDebit {
                calls,
                request_bytes,
                response_bytes,
                bytes_out,
                hold_concurrency,
            };
            let ok = u.can_admit(&spec, debit);
            if ok {
                u.apply(debit);
            }
            writeln!(
                f,
                "	debit[0]={calls}
	debit[1]={request_bytes}
	debit[2]={response_bytes}
	debit[3]={bytes_out}
	debit[4]={}
	let ok{idx}=ibx_admit(usage: usage.as_slice(), limits: limits.as_slice(), debit: debit.as_slice())
	if ok{idx}!={ok}: return false
	if ok{idx}:
		if not ibx_apply(edit usage: usage.as_mut_slice(), debit: debit.as_slice()): return false
	if usage[0]!={} or usage[1]!={} or usage[2]!={} or usage[3]!={} or usage[4]!={}: return false",
                hold_concurrency as u8,
                u.calls,
                u.request_bytes,
                u.response_bytes,
                u.bytes_out,
                u.in_flight
            )
            .unwrap();
        }
        writeln!(f, "\treturn true").unwrap();
    }
    for (i, (epoch, held, active)) in [(7, true, 2), (6, true, 2), (7, false, 2), (7, true, 0)]
        .into_iter()
        .enumerate()
    {
        let mut app_accounts = BTreeMap::new();
        app_accounts.insert(
            "x".into(),
            BudgetUsage {
                in_flight: active,
                ..Default::default()
            },
        );
        let live = Arc::new(Mutex::new(LiveSessionState {
            session_grant: GrantSet::default(),
            session_epoch: 7,
            turn_id: 1,
            revoked: false,
            app_accounts,
            pkg_accounts: BTreeMap::new(),
        }));
        drop(BudgetLease {
            live: live.clone(),
            session_epoch: epoch,
            principal: APP_PRINCIPAL.into(),
            family: "x".into(),
            holding_concurrency: held,
        });
        let left = live.lock().unwrap().app_accounts["x"].in_flight;
        writeln!(f,"@export_abi\npub fn test_ibx_release_{i}() -> bool:\n\treturn ibx_release(epoch: {epoch}, current: 7, held: {held}, active: {active})=={left}").unwrap();
    }
}

use exact_grants::policy::{AppGrantPolicy, ModuleGraphInput};
fn harvest_epochs(f: &mut std::fs::File) {
    let s = CapSecSession::new(build_resolved_policy());
    let mut vm = Vm::new(ibex_vm::VmConfig::default()).unwrap();
    for (i, base) in [4, u64::MAX].into_iter().enumerate() {
        {
            let mut state = s.live.lock().unwrap();
            state.session_epoch = base;
            state.turn_id = base;
        }
        writeln!(f,"@export_abi\npub fn test_ibx_epochs_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar clock: FixedArray[u64, 3]=fixed_new()\n\tclock[0]={base}\n\tclock[1]={base}").unwrap();
        for event in [1, 3, 1, 2, 1] {
            match event {
                1 => s.reset_turn(),
                2 => {
                    s.reset_session();
                }
                _ => {
                    s.revoke_all(&mut vm, || {
                        assert!(s.live.try_lock().is_ok());
                    });
                }
            }
            let st = s.live.lock().unwrap();
            writeln!(f,"\tif ibx_epoch(edit words: clock.as_mut_slice(), event: {event})!={event}: return false\n\tif clock[0]!={} or clock[1]!={} or clock[2]!={}: return false",st.session_epoch,st.turn_id,st.revoked as u8).unwrap();
        }
        writeln!(f, "\treturn true").unwrap();
    }
    writeln!(f,"@export_abi\npub fn test_ibx_atomic() -> bool:\n\treturn ibx_live(current: 2,expected: 1,check: false,revoked: false) and not ibx_live(current: 2,expected: 1,check: true,revoked: false) and not ibx_live(current: 2,expected: 2,check: true,revoked: true) and ibx_live(current: 2,expected: 2,check: true,revoked: false) and not ibx_commit(app: true,package: false) and not ibx_commit(app: false,package: true) and ibx_commit(app: true,package: true)").unwrap();
}
