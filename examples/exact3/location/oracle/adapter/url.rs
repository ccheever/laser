use crate::Refusal;
use alloc::string::String;
fn run(op: u32, raw: &str, key: &str, config: &str) -> Result<Option<String>, Refusal> {
    crate::bridge::run(op, raw.as_bytes(), key.as_bytes(), config)
        .map(|r| (r.1 != 0).then(|| r.string()))
}
fn one(op: u32, s: &str) -> String {
    run(op, s, "", "").unwrap().unwrap()
}
pub fn canonical(s: &str) -> String {
    one(0, s)
}
pub fn fragment_of(s: &str) -> String {
    one(1, s)
}
pub fn encode_fragment(s: &str) -> String {
    one(2, s)
}
pub fn location_of(s: &str) -> String {
    one(3, s)
}
pub fn protocol_location_of(href: &str, protocol: &str, template: &str) -> Option<String> {
    run(4, href, protocol, template).unwrap()
}
pub fn encode_uri_component(s: &str) -> String {
    one(5, s)
}
pub fn encode_route_segment(s: &str) -> Result<String, Refusal> {
    run(6, s, "", "").map(Option::unwrap)
}
pub fn fragment_id(s: &str) -> Option<String> {
    run(7, s, "", "").unwrap()
}
pub fn decode_url(s: &str, plus: bool) -> String {
    one(8 + plus as u32, s)
}
pub fn search_param_url(s: &str, key: &str) -> String {
    run(10, s, key, "").unwrap().unwrap()
}
