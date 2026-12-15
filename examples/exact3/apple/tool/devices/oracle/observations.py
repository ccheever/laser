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
    (examples/"observations.inc").write_text(rust+"}\n")
