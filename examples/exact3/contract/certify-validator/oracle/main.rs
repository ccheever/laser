use api::*;
mod driver;
fn answer(s: &str) -> Option<String> {
    if s.trim_start().starts_with('{') {
        let v: std::collections::BTreeMap<String, &serde_json::value::RawValue> =
            serde_json::from_str(s).ok()?;
        if v.contains_key("wire") && !v.contains_key("root") {
            macro_rules! typed {
            ($($ty:ident),*)=>{match serde_json::from_str::<&str>(v["wire"].get()).ok()? {
                $(stringify!($ty)=>return serde_json::to_string(&serde_json::from_str::<$ty>(v.get("value")?.get()).ok()?).ok(),)*
                _=>return None
            }}
        }
            typed!(
                Certificate,
                CertNode,
                SplitRule,
                SafeArithCheck,
                ArithOp,
                LinearIneq,
                VarDomain
            )
        }
    }
    let cert: Certificate = serde_json::from_str(s).ok()?;
    Some(match validate(&cert) {
        Ok(v) => serde_json::to_string(&(v.obligation, v.steps_checked)).unwrap(),
        Err(e) => e.to_string(),
    })
}
fn main() {
    driver::run(answer)
}
