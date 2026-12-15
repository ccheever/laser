use exact_auth_oauth::{AccountSnapshot, AccountState, AuthOutcome};
use exact_plan::{Plan, TypesId, Value};
use std::sync::OnceLock;

pub(crate) fn tag(state: AccountState) -> u32 {
    match state {
        AccountState::SignedOut => 0,
        AccountState::SignedIn => 1,
        AccountState::Locked => 2,
        AccountState::Unavailable => 3,
    }
}
pub fn state_name(state: AccountState) -> &'static str {
    static LABELS: [OnceLock<String>; 4] = [const { OnceLock::new() }; 4];
    let mut buf = [0; 11];
    let n = ad_bindings::ad_state_name(tag(state), &mut buf).unwrap();
    let text = std::str::from_utf8(&buf[..n as usize]).unwrap();
    let loan = LABELS[tag(state) as usize].get_or_init(|| text.to_owned());
    assert_eq!(loan, text);
    loan
}

fn project(
    plan: &Plan,
    ty: TypesId,
    outcome: bool,
    state: u32,
    a: &str,
    b: &str,
    ok: bool,
    retryable: bool,
) -> Result<Value, String> {
    let fields = plan.type_(ty).fields;
    let mut ids = fields.iter();
    let mut values = Vec::new();
    let mut error = String::new();
    let mut name = "";
    let mut job = [0; 3];
    let mut text = [0; 48];
    loop {
        let op = ad_bindings::ad_project(
            &mut job,
            fields.len,
            &name.as_bytes()[..name.len().min(10)],
            outcome,
            state,
            ok,
            retryable,
            &mut text,
        )
        .unwrap();
        let literal = || std::str::from_utf8(&text[..job[2] as usize]).unwrap();
        match op {
            0 => return Ok(Value::record(values)),
            1 => name = plan.str(plan.field(ids.next().unwrap()).name),
            2 => values.push(Value::str(a)),
            3 => values.push(Value::str(b)),
            4 => values.push(Value::str(literal())),
            5 | 6 => values.push(Value::Bool(op == 6)),
            7 | 9 => error.push_str(literal()),
            8 => error.push_str(name),
            10 => return Err(error),
            12 => values.push(Value::str("")),
            _ => unreachable!("invalid projection continuation"),
        }
    }
}
pub fn account_value(plan: &Plan, ty: TypesId, s: &AccountSnapshot) -> Result<Value, String> {
    project(
        plan,
        ty,
        false,
        tag(s.state),
        &s.subject,
        &s.error,
        false,
        false,
    )
}
pub fn outcome_value(plan: &Plan, ty: TypesId, o: &AuthOutcome) -> Result<Value, String> {
    project(plan, ty, true, 0, o.code, &o.message, o.ok, o.retryable)
}
