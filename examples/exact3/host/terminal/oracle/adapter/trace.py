"""Witness a successful ABI return once per function and Rust test thread."""
import re
from pathlib import Path

def trace(bindings, work):
    src = Path(bindings).read_text()
    def insert(m):
        return m[0] + '''
    thread_local! { static SEEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    SEEN.with(|seen| {
        if !seen.replace(true) {
            use std::io::Write;
            let mut f=std::fs::OpenOptions::new().create(true).append(true)
                .open(std::env::var_os("TERM_WITNESS").unwrap()).unwrap();
            let line=format!("{}\\tFUNCTION\\n",std::thread::current().name().unwrap_or(""));
            f.write_all(line.as_bytes()).unwrap();
        }
    });
'''.replace("FUNCTION",m[1])
    instrumented,n = re.subn(r"let st = unsafe \{ laser_(term_\w+)\(.*\n    LaserError::from_status\(st\)\?;",insert,src)
    assert n and n==src.count("pub fn term_")
    output = work/"instrumented.rs"
    output.write_text(instrumented)
    return str(output)

def calls(log, witness):
    tests={k:set() for k in re.findall(r"^test (\S+) \.\.\. ok$",log,re.M)}
    for line in witness.read_text().splitlines():
        test,fn=line.split("\t")
        if test in tests:
            tests[test].add(fn)
    return {test:sorted(fns) for test,fns in sorted(tests.items())}
