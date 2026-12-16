// Exercise the original boot and invocation paths at each refusal boundary.
use exact_core_link::DYNAMIC;
use exact_core_plan::{ActionError, StyleColumn, boot_selected};
use exact_plan::{ActionsId, Value};

fn main() {
    let plan = contract::compile(include_str!("event.contract")).unwrap();
    const MAX: f64 = 9_007_199_254_740_991.;
    for now in [-f64::from_bits(1), -0., 0., f64::from_bits(1), MAX, MAX + 1.,
                f64::NEG_INFINITY, f64::INFINITY, f64::NAN] {
        for column in [false, true] {
            let links = if column { DYNAMIC.in_column(StyleColumn::Web) } else { DYNAMIC };
            let ans = boot_selected(&plan, 1, Default::default(), "/", now, links);
            let msg = ans.err().unwrap_or_default();
            let status = match msg.as_str() {
                "" => 0,
                "launch clock must fit the exact nonnegative millisecond range" => 1,
                "supply the host metric column before boot" => 2,
                _ => panic!("unexpected boot refusal {msg}"),
            };
            println!("launch\t{}\t{column}\t{status}\t{msg:?}", now.to_bits());
        }
    }
    let mut s = exact_core_link::boot(&plan, 1, Default::default(), StyleColumn::Web).unwrap();
    let total = u32::try_from(plan.actions.len()).unwrap();
    let args = [Value::str("after"), Value::str("extra")];
    for id in [total, u32::MAX, total - 1] {
        let expected = plan.actions.get(usize::try_from(id).unwrap()).map_or(0, |a| a.params.len);
        for actual in [0, 2, 1] {
            let answer = s.action(ActionsId(id), &args[..actual]);
            let status = match &answer {
                Ok(()) => 0,
                Err(ActionError::UnknownAction(action)) if action.0 == id => 9,
                Err(ActionError::Arity { action, expected: n, actual: m })
                    if action == "change" && *m == actual && *n == 1 => 11,
                _ => panic!("unexpected answer {answer:?}"),
            };
            println!("action\t{id}\t{total}\t{expected}\t{actual}\t{status}\t{answer:?}");
        }
    }
}
