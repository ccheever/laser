// Executable examples for JSON.md. These probe typed serde, separately
// from the Value and IgnoredAny oracles.
#![allow(dead_code)]
use serde::Deserialize;
#[derive(Deserialize)]
struct Named {
    id: u8,
    opt: Option<u8>,
}
#[derive(Deserialize)]
struct Defaults {
    #[serde(rename = "key", alias = "old")]
    id: u8,
    #[serde(default)]
    count: u8,
    #[serde(default)]
    opt: Option<u8>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Strict {
    id: u8,
}
#[derive(Deserialize)]
struct Pair(u8, bool);
#[derive(Deserialize)]
struct New(u8);
#[derive(Deserialize)]
struct Unit;
#[derive(Deserialize)]
enum External {
    Variant,
    N(u8),
    T(u8, bool),
    S { id: u8 },
}
#[derive(Deserialize)]
#[serde(tag = "kind")]
enum Internal {
    Variant,
    S { id: u8 },
    N(Strict),
}
#[derive(Deserialize)]
struct Flat {
    x: bool,
    #[serde(flatten)]
    inner: Named,
}
fn main() {
    let mut count = 0;
    macro_rules! check {
        ($ty:ty,$ok:expr,$($s:expr),+) => {
            $(assert_eq!(serde_json::from_slice::<$ty>($s.as_bytes()).is_ok(),$ok,"{} {}",stringify!($ty),$s);
            count+=1;)+
        }
    }
    check!(
        Named,
        true,
        r#"{"id":1}"#,
        r#"{"id":2,"x":1e400}"#,
        r#"{"id":2,"x":"\ud800"}"#,
        r#"{"id":1,"a":0,"a":0}"#,
        "[1,null]",
        "[1,2]"
    );
    check!(
        Named,
        false,
        "[1]",
        "[1,null,3]",
        r#"{"id":1,"\u0069d":1}"#,
        r#"{"id":256}"#,
        r#"{"id":-0}"#,
        r#"{"id":1.0}"#,
        "{}"
    );
    check!(Defaults, true, "[1]", r#"{"key":1}"#, r#"{"old":1}"#);
    check!(
        Defaults,
        false,
        r#"{"id":1}"#,
        r#"{"key":1,"old":2}"#,
        r#"{"key":1,"count":null}"#
    );
    check!(Strict, true, "[1]", r#"{"id":1}"#);
    check!(Strict, false, r#"{"id":1,"x":null}"#);
    check!(Pair, true, "[1,true]");
    check!(Pair, false, "[1]", "[1,true,0]", r#"{"0":1,"1":true}"#);
    check!(New, true, "1");
    check!(New, false, "[1]");
    check!(Unit, true, "null");
    check!(Unit, false, "[]", "{}");
    check!(Option::<New>, true, "null", "1");
    check!(Option::<New>, false, "false");
    check!(
        External,
        true,
        r#""Variant""#,
        r#"{"Variant":null}"#,
        r#"{"N":1}"#,
        r#"{"T":[1,true]}"#,
        r#"{"S":{"id":2}}"#,
        r#"{"S":[2]}"#
    );
    check!(
        External,
        false,
        r#"{"Variant":{}}"#,
        r#"{"N":[1]}"#,
        r#"{"N":1,"N":1}"#,
        r#""S""#
    );
    check!(
        Internal,
        true,
        r#"["S",1]"#,
        r#"["Variant"]"#,
        r#"["N",1]"#,
        r#"{"kind":"Variant","x":0}"#,
        r#"{"id":3,"kind":"S"}"#,
        r#"{"kind":"N","id":1}"#
    );
    check!(
        Internal,
        false,
        r#"{"kind":"S","kind":"S","id":3}"#,
        r#"{"kind":"X"}"#,
        r#"{"id":1}"#,
        r#"{"kind":"Variant","x":1e400}"#
    );
    check!(
        Flat,
        true,
        r#"{"id":1,"x":true}"#,
        r#"{"x":false,"id":2,"extra":0}"#
    );
    check!(
        Flat,
        false,
        "[true,1,null]",
        r#"{"x":true}"#,
        r#"{"id":1,"x":true,"id":2}"#,
        r#"{"x":true,"id":2,"extra":1e400}"#
    );
    println!("{count} derive acceptance assertions");
}
