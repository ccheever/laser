use exact_route::*;
use serde_json::{json, Value as V};
use std::io::{self, BufRead};
fn reference(q:&V)->V {
    let a=q["arg"].as_str().unwrap_or("");
    let key=q["name"].as_str().unwrap_or("");
    match q["op"].as_str().unwrap() {
        "canonical"=>json!(canonical(a)),
        "location"=>json!(location_of(a)),
        "fragment"=>json!(fragment_of(a)),
        "component"=>json!(encode_uri_component(a)),
        "fragment_id"=>json!(fragment_id(a)),
        "search"=>json!(loc::search_param_url(a,key)),
        "protocol"=>json!(protocol_location_of(a,key,q["template"].as_str().unwrap())),
        "params_map"=>json!(serde_json::from_value::<Params>(q["arg"].clone()).unwrap()),
        _=>panic!("{q}"),
    }
}
fn main() {
    for line in io::stdin().lock().lines() {
        let request:V=serde_json::from_str(&line.unwrap()).unwrap();
        println!("{}", reference(&request));
    }
}
