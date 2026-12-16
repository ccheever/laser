// Access private functions in their unchanged files. The library and
// serde_json come from the same Cargo graph as the integration tests.
extern crate contract;
mod permissions;
#[path="json.rs"]
mod reference;
mod k { include!("abi/json_types.rs"); }
use serde_json::Value;
use std::hint::black_box;

fn samples() -> Vec<Value> {
    let source = include_str!("json.rs").split("#[cfg(test)]").nth(1).unwrap();
    let mut inputs = vec![Value::Null, Value::Bool(false), Value::from(1)];
    for (_, value) in source.split('"').enumerate().filter(|(i,_)| i%2==1) {
        if !value.starts_with('{') { inputs.push(value.into()); }
    }
    for value in ["enum<>","enum<<>","enum<ä>","enum<","enum<a>>","enum<T<X>>",
                  "json<>","json<","json<>>","json< >","json<> []","json<[][]>",
                  "option<","option<json<>","option<json<>>"," option< json<X> > ",
                  "option<\u{3000}any\t>[]"," \u{2003}json<X>\u{a0}","\r\n","\0",
                  "AA","A","Z","@","[","A0","A9","A:","A/","Aa","Az","A{","A`","A_",
                  "AÉ","Z_09","string","Bool","any[]","Bad-Name","[][","bool[ ]"] {
        inputs.push(value.into());
    }
    inputs
}

fn reference_answer(value: &Value) -> u8 {
    u8::from(reference::is_json(value)) + 2*u8::from(reference::json_holds(value.as_str().unwrap_or_default()))
}

fn answer(value: &Value) -> u8 {
    let s=value.as_str().unwrap_or_default().as_bytes();
    u8::from(k::cli_is_json(s).unwrap()) + 2*u8::from(k::cli_json_holds(s).unwrap())
}

fn main() {
    let mode=std::env::args().nth(1).unwrap();
    let inputs=samples();
    if mode=="permissions" { return permissions::cases(); }
    if mode=="raw_permissions" { return permissions::raw_cases(); }
    if mode=="vectors" {
        println!("{}",reference::HOLDS);
        // Preserve the original benchmark corpus and generator seed stream.
        let guards=["option<json<x>a", "option<json<x>>", "option<json<x>",
                    "option<option< A`>", "option<option< A>>", "option< A`",
                    "option< A>", "option<>", "option<a", "option<Z>"];
        for value in inputs.into_iter().chain(guards.map(Value::from)) {
            println!("{}\t{}",value,reference_answer(&value));
        }
    } else if mode=="generate" {
        let mut seed=1133011u32;
        let mut rand=|n:usize| {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed>>8) as usize % n
        };
        let mut checked=0;
        for _ in 0..100_000 {
            let mut s=inputs[rand(inputs.len())].as_str().unwrap_or_default().to_owned();
            for _ in 0..rand(12) {
                s=match rand(9) {
                    0=>format!("option<{s}>"),1=>format!("{s}[]"),2=>format!("json<{s}>"),
                    3=>format!("enum<{s}>"),4=>format!("option<{s}"),5=>format!(" {s}\n"),
                    6=>format!("\u{2028}{s}\u{85}"),7=>format!("{s}{}",
                        char::from_u32(rand(128) as u32).unwrap()),_=>format!("{s}>")};
            }
            let v=Value::String(s);
            assert_eq!(answer(&v),reference_answer(&v),"{v}");
            checked+=1;
        }
        println!("{checked}");
    } else {
        let f=if mode=="k" {answer} else {reference_answer};
        let now=std::time::Instant::now();
        let mut count=0u64;
        for _ in 0..10000 {
            for s in &inputs { count+=u64::from(f(black_box(s))); }
        }
        println!("{} {}",count,now.elapsed().as_nanos());
    }
}
