"""Use seed tables and guard expressions from the original ignored tests.
No device observation is inferred from a manufactured transcript."""
from pathlib import Path

def observations(tests,examples):
    rust='use serde_json::{Value,json};\npub fn run(){\n'
    for group in ["rulings","buttons"]:
        src=(tests/(group+".rs")).read_text()
        loop=src[src.index("for (seed, diagnostic) in ["):]
        guard="failures.iter().any(|e| e.contains(diagnostic))"
        if group=="buttons":
            guard=guard.replace("failures.","errors.")
            assert guard in loop and "failures.extend(errors)" in loop
        else:
            assert guard in loop and "failures.is_empty()" in loop
        rust+=loop[:loop.index("] {")+3]+'''
          for failures in [vec![],vec!["unrelated".to_string()],
              vec!["wrong".into(),format!("entry: {diagnostic} expected")],
              vec![format!("suffix {diagnostic}")]] {
            let errors=&failures;
            let ok=if seed.is_empty(){failures.is_empty()} else {'''+guard+'''};
            println!("{}",json!(["'''+group+'''",json!(failures).to_string(),seed,diagnostic,ok]));
          }
        }
        '''
    src=(tests/"fixtures.rs").read_text()
    loop=src[src.index("for (seed, fixture, message) in ["):]
    guard=loop[loop.index("let caught ="):loop.index("let table:")]
    rust+=loop[:loop.index("] {")+3]+"""
        if seed.is_empty() {continue}
        let row=|name:&str, text:&str|json!({"name":name,"failures":[{"diagnostic":"unrelated"},{"diagnostic":text}]});
        for (rows,aborted) in [
            (vec![row("wrong",message),row(fixture,"wrong")],None),
            (vec![row("wrong","other"),row(fixture,&format!("record {message} observed"))],None),
            (vec![],Some(format!("launch aborted {message}"))),
            (vec![],Some(String::from("other failure"))),
        ]{
           """+guard+"""
           println!("{}",json!(["fixture",json!(rows).to_string(),fixture,message,aborted.unwrap_or_default(),caught]));
        }
    }
    """
    src=(tests/"wire.rs").read_text()
    normalize=src[src.index("for row in &mut expected"):src.index("    crate::hourly")]
    counts=src[src.index("vec![0, 1,"):].split("],")[0]+"]"
    actual=src[src.index("rows.iter()\n                .map(|row| row["):].split("(),")[0]+"()"
    condition=src[src.index("aborted != 1"):].split(" {")[0].replace("server.received.len()","received")
    rust+="""
    for name in ["Cancelled","Consumed","Ignored","Applied","","cancelled"]{
        let mut expected=vec![json!({"delivery":name})];
        """+normalize+"""
        println!("{}",json!(["delivery",name,expected[0]["delivery"]]));
    }
    let counts:Vec<u64>="""+counts+""";
    for index in 0..counts.len()+5 {
        let mut rows:Vec<_>=counts.iter().map(|v|json!({"wireDeliveries":v})).collect();
        if index<counts.len() { rows[index]["wireDeliveries"]=json!(counts[index]+1); }
        if index==11 {rows.pop();}
        if index==12 {rows.push(json!({"wireDeliveries":2}));}
        let received=if index==13 {4}else{3};
        let aborted=if index==14 {0}else{1};
        let ok=!("""+condition+""") && """+actual+"""==counts;
        println!("{}",json!(["wire",json!(rows).to_string(),received,aborted,ok]));
    }
    """
    (examples/"observations.inc").write_text(rust+"}\n")
