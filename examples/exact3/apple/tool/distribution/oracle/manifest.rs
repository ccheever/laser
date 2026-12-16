// The original Contract crate remains linked in both test configurations.
use contract::Manifest;
use serde_json::{json, Value};
mod k {
    include!(env!("DIST_BINDINGS"));
}
include!(concat!(env!("DIST_LIB"), "/transport.rs"));

fn check(value: Value, record: bool) -> Value {
    let manifest = Manifest {
        json: value,
        ..Manifest::default()
    };
    let want = manifest.auth().map(|x| x.map(|a| a.callback));
    assert_eq!(selection(&manifest.json), want, "{}", manifest.json);
    if !record {
        return Value::Null;
    }
    let (mut words, mut bytes) = (vec![], vec![]);
    transfer(&manifest.json, "", 0, &mut words, &mut bytes);
    json!([words, bytes, want])
}
fn main() {
    let count = std::env::args().nth(1).unwrap().parse::<u32>().unwrap();
    let account = exact_apple_tool::root().join("contract/tests/fixtures/account");
    let base = Manifest::read(&account).unwrap().json;
    let mut cases = vec![
        json!(null),
        json!({}),
        json!({"auth":null}),
        json!({"auth":{}}),
        json!({"auth":{"scope":"old"}}),
        json!({"auth":[]}),
        base.clone(),
    ];
    for (key, value) in [
        ("kind", json!("other")),
        ("kind", json!("")),
        ("kind", json!(true)),
        ("clientId", json!(" \t")),
        ("callback", json!("https://example.com/oauth")),
        ("callback", json!("org.exämple:/oauth")),
        ("secret", json!("exact.presence.key")),
        ("issuer", json!("http://host/path")),
        ("issuer", json!("https://good.test/")),
        ("authorizationEndpoint", json!("mailto:abc")),
        ("tokenEndpoint", json!("https://user@place/")),
        ("scopes", json!([])),
        ("scopes", json!(["x y"])),
        ("scopes", json!([1])),
        ("web", json!(1)),
        ("web", json!({"kind":"bad"})),
        ("extra", json!("x")),
        (
            "web",
            json!({"kind":"cookie-session","session":"/session","signIn":"/in","signOut":"/out"}),
        ),
        ("web", json!({"kind":"cookie-session","session":"/../bad"})),
    ] {
        let mut x = base.clone();
        x["auth"][key] = value;
        cases.push(x);
    }
    let fixed: Vec<_> = cases.into_iter().map(|v| check(v, true)).collect();
    let mut r = 0xa77ed31u32;
    for i in 0..count {
        r ^= r << 13;
        r ^= r >> 17;
        r ^= r << 5;
        let mut x = base.clone();
        let ch = char::from_u32(r % 0x110000).unwrap_or('z');
        let key = [
            "callback",
            "secret",
            "issuer",
            "clientId",
            "authorizationEndpoint",
            "tokenEndpoint",
            "scopes",
            "web",
            "kind",
            "other",
        ][(r % 10) as usize];
        x["auth"][key] = match (r >> 4) % 10 {
            0 => json!(null),
            1 => json!(false),
            2 => json!([format!("scope{ch}")]),
            3 => json!(format!("app.a{i}:/oauth")),
            4 => json!(format!("https://host{i}.org/{ch}")),
            5 => json!(""),
            6 => {
                json!({"kind":"cookie-session","session":"/a","signIn":"/b","signOut":format!("/c{ch}")})
            }
            _ => json!(format!("a{ch}.{r}")),
        };
        check(x, false);
    }
    println!("{}", json!([fixed, count]));
}
