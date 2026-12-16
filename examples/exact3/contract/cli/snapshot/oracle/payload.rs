use serde_json::{Value,json};
use contract::snapshot::payload_bytes;
mod k { include!("abi/payload.rs"); }
include!("value.rs");

fn hex(s:&[u8])->String { s.iter().map(|x|format!("{x:02x}")).collect() }

fn check(k:&str,g:&str,s:&str,v:&Value,record:bool) {
    let mut tape=Vec::new();
    encode_snapshot_value(v,&mut tape);
    let expected=match payload_bytes(k,g,s,v) {
        Ok(n)=>n as i64,
        Err(msg)=> {
            let n=msg.split_whitespace().nth(4).unwrap().parse::<i64>().unwrap();
            assert_eq!(msg,format!("attributes and state budget {n} bytes (conservative JSON bound); the limit is 4096 bytes; shorten the state"));
            -n
        }
    };
    if record {
        println!("{}\t{}\t{}\t{}\t{expected}",hex(k.as_bytes()),hex(g.as_bytes()),hex(s.as_bytes()),hex(&tape));
    } else {
        assert_eq!(k::cli_payload_bytes(k.as_bytes(),g.as_bytes(),s.as_bytes(),&tape).unwrap(),expected,"{k:?} {g:?} {s:?} {v:?}");
    }
}

fn main(){
    if std::env::args().nth(1).is_some(){
        let mut seed=956_u64;
        for i in 0..1_000_000 {
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mut v=match i%8 {
                0=>json!(f64::from_bits(seed)),
                1=>json!(seed as i64),
                2=>json!(seed),
                3=>json!(format!("{}\n/\u{2028}{}",seed,char::from((seed>>32) as u8))),
                4=>json!({"s":[i%3==0,null],"n":seed}),
                5=>json!([[],{},null]),
                6=>json!("\u{2029}".repeat((seed%31) as usize)),
                _=>json!(seed%2==0)
            };
            for _ in 0..seed%3 {v=Value::Array(vec![v]);}
            check("train","g","s",&v,false);
        }
        println!("1000000");
        return;
    }
    let load=|file:&str|->Value {
        serde_json::from_slice(&std::fs::read(std::path::Path::new(&std::env::var("RUST_TREE").unwrap())
            .join("contract/tests/reference/host/apple/tests/ExactKitTests/SnapshotFixtures").join(file)).unwrap()).unwrap()
    };
    let envelope=load("activity-envelope.json");
    let a=&envelope["attributes"];
    for row in envelope["cases"].as_array().unwrap(){
        check(a["kind"].as_str().unwrap(),a["generation"].as_str().unwrap(),a["shape"].as_str().unwrap(),&row["state"],true);
    }
    let digest="a".repeat(64);
    for row in load("activity-numbers.json").as_array().unwrap(){
        let bits=u64::from_str_radix(row["bits"].as_str().unwrap(),16).unwrap();
        check("train",&digest,&digest,&json!(f64::from_bits(bits)),true);
    }
    for v in [json!(i64::MIN),json!(u64::MAX),json!(10000000000000000000u64),json!(-1),
              json!(["",false,true,null,[],{}]),json!(["\u{1f} !\"#/0[\\]\u{2027}\u{2028}\u{2029}\u{202a}"]),
              json!(1e-4),json!(1e-5),json!(1e-6),json!(1e-99),json!(1e-100),json!(1e99),json!(1e100),
              json!(9007199254740992.0),json!(9007199254740994.0),json!(9010000000000000.0),json!(1e16),json!(1.1e16),json!(1e-9),json!(1e-10),json!(1e-8),json!(-0.0025),json!(23.5),json!(201.0),json!(190.0)]{
        check("/","🦀","\n",&v,true);
    }
    for n in [4095,4096,4097] {
        let base=payload_bytes("","","",&json!("")).unwrap();
        check("","","",&json!("x".repeat(n-base)),true);
    }
}
