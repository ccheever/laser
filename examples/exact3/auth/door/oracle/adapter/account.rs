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
    let mut names = Vec::new();
    for id in plan.type_(ty).fields.iter() {
        let name = plan.str(plan.field(id).name);
        names.extend_from_slice(&u32::try_from(name.len()).unwrap().to_le_bytes());
        names.extend_from_slice(name.as_bytes());
    }
    let mut dst = vec![0; 128];
    loop {
        let n = ad_bindings::ad_record(
            &names,
            outcome,
            state,
            a.as_bytes(),
            b.as_bytes(),
            ok,
            retryable,
            &mut dst,
        )
        .unwrap();
        match n {
            0 => dst.resize(dst.len().checked_mul(2).unwrap(), 0),
            n if n < 0 => {
                dst.truncate((-n) as usize);
                return Err(String::from_utf8(dst).unwrap());
            }
            n => return Ok(Value::from_bytes(&dst[..n as usize]).unwrap()),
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
