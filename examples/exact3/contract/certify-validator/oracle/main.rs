use api::*;
mod driver;
fn answer(s: &str) -> Option<String> {
    let cert: Certificate = serde_json::from_str(s).ok()?;
    Some(match validate(&cert) {
        Ok(v) => serde_json::to_string(&(v.obligation, v.steps_checked)).unwrap(),
        Err(e) => e.to_string(),
    })
}
fn main() {
    driver::run(answer)
}
