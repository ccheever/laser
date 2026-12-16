use exact_studio_api::*;
use serde::de::DeserializeOwned;
use serde::Serialize;
fn lit(s: &[u8]) -> String {
    s.iter().map(|b| format!("\\x{b:02x}")).collect()
}
fn sample<T: DeserializeOwned + Serialize>(t: u32, i: usize, s: &str) {
    let value = serde_json::from_str::<T>(s);
    let actual = value.map(|v| serde_json::to_vec(&v).unwrap());
    let call = match t {
        34 => "st_call(phase: 0, src",
        35 => "st_call(phase: 1, src",
        17 => "st_call(phase: 2, src",
        _ => "",
    };
    let call = if call.is_empty() {
        format!("st_codec(root: {t}, s")
    } else {
        call.into()
    };
    println!("pub fn test_st_{t}_{i}() -> bool:\n\tvar dst: FixedArray[u8, 2048]=fixed_new()\n\tlet n={call}: b\"{}\", edit dst: dst.as_mut_slice())",lit(s.as_bytes()));
    match actual {
        Ok(v) => println!(
            "\treturn n=={} and dst.as_slice().eq_at(0, b\"{}\")",
            v.len(),
            lit(&v)
        ),
        Err(_) => println!("\treturn n== -2"),
    }
}
fn main() {
    let b = Bounds::DECLARED;
    println!("pub fn test_st_declared() -> bool:\n\treturn st_declared(true)=={} and st_declared(false)=={}", b.live,b.refreshes);
    let cached = r#"{"design":"d","preview":{"url":"λ","seen":[{"texts":{"test_id":"x","texts":["a","b"]}},{"style":{"test_id":"y","property":"z","value":null}}]}}"#;
    let scenario=r#"{"host":"engine","url":"notes:/","name":"one","prefix":["back",{"press":"λ"},{"type":{"text":"x","test_id":"y"}}],"fixture":[{"method":"GET","url":"x","reply":{"response":{"body":"a","status":65535}}},{"url":"b","method":"PUT","reply":{"failed":"offline"}}],"reads":[{"texts":"x"},{"style":{"property":"color","test_id":"a"}}],"cached":CACHED}"#.replace("CACHED",cached);
    let declare = format!(r#"{{"declare":[{scenario}]}}"#);
    for (i, s) in [
        declare.as_str(),
        r#"{"select":"abc"}"#,
        r#"{"deselect":"x"}"#,
        r#"{"input":{"input":"back","scenario":"abc"}}"#,
        r#"{"edit":{"token":"x","value":"1"}}"#,
        r#"{"tick":{"wait_ms":18446744073709551615}}"#,
        r#""read""#,
        r#"{"read":null}"#,
        r#"{"read":{}}"#,
        r#"{"tick":{"wait_ms":-1}}"#,
        r#"{"select":1}"#,
        r#"{"declare":[]}"#,
        r#"{"input":{}}"#,
        r#"{"select":"a","read":null}"#,
        "",
        r#""bad""#,
    ]
    .iter()
    .enumerate()
    {
        sample::<Op>(34, i, s)
    }
    let board=r#"{"board":{"bounds":{"live":4,"refreshes":2},"cards":[{"name":"a","host":"web","current":true,"live":false,"refreshing":false,"preview":CACHED}],"design":"0"}}"#.replace("CACHED",cached);
    for (i, s) in [
        board.as_str(),
        r#"{"edited":{"design":"x","copies":[["a","kept"],["b","reopen"],["c","replayed"]]}}"#,
        r#"{"ticked":{"started":["a"],"finished":[],"running":1}}"#,
        r#"{"edited":{"design":"a","copies":[["a","bad"]]}}"#,
    ]
    .iter()
    .enumerate()
    {
        sample::<Said>(35, i, s)
    }
    for (i, c) in [
        Code::Unknown,
        Code::Declared,
        Code::NoHost,
        Code::LiveBound,
        Code::NotReproduced,
        Code::Edit,
    ]
    .into_iter()
    .enumerate()
    {
        let m = "quote \"\\\nλ";
        let v = serde_json::to_string(&Refused::new(c, m, "fix")).unwrap();
        sample::<Refused>(17, i, &v);
        println!("pub fn test_st_new_{i}() -> bool:\n\tvar dst: FixedArray[u8, {}]=fixed_new()\n\tlet n=st_new(code: {i}, message: b\"{}\", fix: b\"fix\", edit dst: dst.as_mut_slice())\n\treturn n=={} and dst.as_slice().eq_at(0, b\"{}\")",v.len(),lit(m.as_bytes()),v.len(),lit(v.as_bytes()));
    }
    for (i, s) in [
        r#"{"live":0,"refreshes":1,"extra":[]}"#,
        r#"{"live":1,"live":2,"refreshes":1}"#,
        r#"{"live":null,"refreshes":0}"#,
        r#"{"live":1}"#,
        "[1,2]",
        "[1]",
        "[1,2,3]",
        r#"{"l\u0069ve":1,"refreshes":4}"#,
    ]
    .iter()
    .enumerate()
    {
        sample::<Bounds>(14, i, s)
    }
    for (i,depth) in [126,127,128,200,512].into_iter().enumerate(){
        let z=format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
        sample::<Bounds>(14,20+i,&format!(r#"{{"zz":{z},"live":1,"refreshes":2}}"#));
        sample::<Refused>(17,20+i,&format!(r#"{{"code":"edit","message":"x","fix":"y","zz":{z}}}"#));
        sample::<Bounds>(14,30+i,&format!(r#"{{"zz":[{z},],"live":1,"refreshes":2}}"#));
    }
    sample::<Said>(35,10,r#"{"edited":{"design":"a","copies":[["a","kept","extra"]]}}"#);
    for (i, s) in [
        r#"{"live":4,"refreshes":2,"x":1e309}"#,
        r#"{"live":4,"refreshes":2,"x":"\uD800"}"#,
        r#"{"live":4,"refreshes":2,"x":{"\ude00":1}}"#,
        r#"{"live":4,"refreshes":2,"x":1e-999}"#,
        r#"{"live":4,"refreshes":2} x"#,
        r#"{"live":4,"refreshes":2,"x":"\uD80g"}"#,
        r#"{"live":4,"refreshes":2,"\ude00":1}"#,
        r#"{"live":4,"refreshes":2,"x":[-1.0e+309, 1e]}"#,
        r#"{"live":4,"refreshes":2,"x":{"a":[0,]}}"#,
        r#"{"live":4,"refreshes":2,"x":01}"#,
    ].iter().enumerate() { sample::<Bounds>(14,40+i,s); }
    sample::<Refused>(17,40,r#"{"code":"edit","message":"x","message":"z","fix":"y"}"#);
    sample::<Refused>(17,41,r#"{"code":"edit","message":"\ud800","fix":"y"}"#);
    sample::<Said>(35,40,r#"{"edited":{"design":"a","copies":[["a"]]}}"#);
    sample::<Card>(16,40,r#"{"name":"a","host":"x","live":null,"refreshing":true,"current":true}"#);
    let mut seed = 47u32;
    for i in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let status = if i == 0 { 65536 } else { seed % 90000 };
        sample::<Reply>(
            31,
            i,
            &format!(r#"{{"response":{{"body":"\u03bb","status":{status}}}}}"#),
        );
    }
}
