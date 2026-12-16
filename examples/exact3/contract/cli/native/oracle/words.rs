use contract::{Manifest, native};
use serde_json::{Value, json};
#[allow(dead_code)]
#[path="abi/words.rs"]
mod words_abi;
#[path="adapter/words.rs"]
mod adapter;

fn check(mode:u32, value:&Value, p:&str, record:bool) {
    let key=["modules","data","hatches","hatches","hatches"][mode as usize];
    let mut m=Manifest::default();
    if !value.is_null() || p!="absent" {m.json=json!({(key):value});}
    let expected=match mode {
        0=>native::roster(&m),
        1=>native::data_words(&m),
        2=>native::hatch_words(&m),
        3=>native::hatches_on(&m,p),
        _=>native::hatch_rows(&m).map(|rows|rows.into_iter().map(|(s,b)|format!("{s}={b}")).collect()),
    };
    if record {
        println!("{}",json!([mode,m.json.get(key).map(ToString::to_string).unwrap_or_default(),p,expected]));
    } else {
        let actual=if mode==4 {
            adapter::project(&m,mode,p).map(|rows|rows.into_iter().map(|(s,b)|format!("{s}={b}")).collect())
        } else {adapter::names(&m,mode,p)};
        assert_eq!(expected,actual,"{mode} {value} {p}");
    }
}

fn main() {
    if std::env::args().nth(1).as_deref()==Some("sweep") {
        let mut seed=427u32;
        let mut count=0;
        for _ in 0..1_000_000 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let name=format!("w-{}{}", (b'a'+(seed%26) as u8) as char,seed>>8);
            let p=native::HATCH_PLATFORMS[(seed as usize>>6)%7];
            let v=match seed%12 {
                0=>json!([name,name]),1=>json!({(name):[p,p]}),2=>json!([name,seed]),
                3=>json!({(name):[p,"bad"]}),4=>json!([name,"z","a"]),
                5=>json!({(name):[p]}),6=>json!([format!("{}\n",name)]),
                7=>json!([name,["a",{"b":true}]]),8=>json!([format!("{}-é",name)]),
                9=>json!([name,"bitmap-x"]),10=>json!({(name):[null]}),_=>json!([name])
            };
            for mode in 0..5 {check(mode,&v,p,false);count+=1;}
        }
        println!("{count}");
        return;
    }
    let source=include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/it/dataset.rs"));
    for field in ["hatches","data"] {
        for line in source.lines() {
            if let Some((_,raw))=line.split_once(&format!("r#\",\"{field}\":")) {
                let value:Value=serde_json::from_str(raw.split("\"#").next().unwrap()).unwrap();
                if field=="data" {check(1,&value,"",true);}
                else {for mode in 2..5 {check(mode,&value,"linux",true);}}
            }
        }
    }
    for mode in 0..5 {
        for value in [json!([]),json!(true),json!(null),json!(["z-y","a-b","dot-a","d-a"]),
                json!(["a-b","c-d","a-b"]),json!([{"b":false}]),json!([""]),json!(["bad\n"]),
                json!(["a-b","c-d","b-d"]),json!(["a-x","a-x"]),json!(["a-9"])] {
            check(mode,&value,"absent",true);
        }
    }
    for tag in ["font-face","color-profile","a-b_1","a--b","foo","annotation-xml"] {
        check(0,&json!([tag]),"",true);
    }
    for name in ["bitmap-a","exact","symbol-z","testid","testid2","x1","bad--end","Ü"] {
        check(1,&json!([name]),"",true);
    }
    for table in [json!({"a":[],"b":[null]}),json!({"one":["linux","android"],"two":["ios"]}),json!({"bad":[false]}),
        json!({"bad":[["deep"]]}),json!({"bad":["a\n"]}),json!({"x\"":null}),json!({"x":null})] {
        check(3,&table,"linux",true);
    }
}
