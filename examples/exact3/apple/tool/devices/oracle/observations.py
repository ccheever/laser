"""Use seed tables and guard expressions from the original ignored tests.
No device observation is inferred from a manufactured transcript."""
from pathlib import Path

def observations(tests,examples):
    rust='use serde_json::{Value,json};\npub fn run(){\n'
    for group in ["rulings"]:
        src=(tests/(group+".rs")).read_text()
        loop=src[src.index("for (seed, diagnostic) in ["):]
        guard="failures.iter().any(|e| e.contains(diagnostic))"
        assert guard in loop and "failures.is_empty()" in loop
        rust+=loop[:loop.index("] {")+3]+'''
          for failures in [vec![],vec!["unrelated".to_string()],
              vec!["wrong".into(),format!("entry: {diagnostic} expected")],
              vec![format!("suffix {diagnostic}")]] {
            let ok=if seed.is_empty(){failures.is_empty()} else {'''+guard+'''};
            println!("{}",json!(["'''+group+'''",json!(failures).to_string(),seed,diagnostic,ok]));
          }
        }
        '''
    (examples/"observations.inc").write_text(rust+"}\n")
