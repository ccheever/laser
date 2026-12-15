use api::*;
mod driver;
fn answer(s: &str) -> Option<String> {
    if s.starts_with("{\"wire\"") {
        let v: std::collections::BTreeMap<String, &serde_json::value::RawValue> =
            serde_json::from_str(s).ok()?;
        macro_rules! typed {
            ($($ty:ident),*)=>{match serde_json::from_str::<&str>(v["wire"].get()).ok()? {
                $(stringify!($ty)=>return serde_json::to_string(&serde_json::from_str::<$ty>(v["value"].get()).ok()?).ok(),)*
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
    let cert: Certificate = serde_json::from_str(s).ok()?;
    Some(match validate(&cert) {
        Ok(v) => serde_json::to_string(&(v.obligation, v.steps_checked)).unwrap(),
        Err(e) => e.to_string(),
    })
}
fn main() {
    driver::run(answer)
}
