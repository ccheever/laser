"""Trace each adapter binding and suppress one call at a time in the same binary."""
from pathlib import Path
import re
import group as g

def instrument(abi, adapters, prefix):
    entries = set()
    for path in adapters:
        entries.update(re.findall(r"\b("+prefix+r"\w+)\(", path.read_text()))
    assert entries
    seen = set()
    def inject(match):
        name = match[1]
        if name not in entries:
            return match[0]
        seen.add(name)
        return match[0]+'''
    if std::env::var("GV_BYPASS").as_deref()==Ok("ENTRY") {
        eprintln!("skipping ENTRY");
        return Err(LaserError::ContractViolation);
    }
    if let Some(path) = std::env::var_os("GV_BINDINGS") {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
        writeln!(f,"ENTRY {}",std::thread::current().name().unwrap()).unwrap();
    }
'''.replace("ENTRY",name)
    source = re.sub(r"(?m)^pub fn (\w+)\([^\n]+\{",inject,abi.read_text())
    assert entries==seen, entries-seen
    abi.with_name("traced.rs").write_text(source)
    return entries

def compare(exe, label, entries):
    trace = g.S/(label+".entries")
    trace.unlink(missing_ok=True)
    out = g.run([exe,"--test-threads=1"], label,env={"GV_BINDINGS":str(trace)})
    calls = {}
    for line in trace.read_text().splitlines():
        entry,case = line.split(" ",1)
        calls.setdefault(entry,set()).add(case)
    assert calls and set(calls)<=entries
    refused = []
    for entry,cases in sorted(calls.items()):
        positive = sorted(c for c in cases if "test "+c+" ... ok" in out)
        assert positive,(entry,cases)
        log = g.run([exe,"--exact",positive[0]],"skip-"+entry,(101,),{"GV_BYPASS":entry})
        assert " ... FAILED" in log and "skipping "+entry in log,(entry,log)
        refused.append(entry)
    return out,dict(entries=len(entries),active=len(calls),refused=len(refused),
                    bypasses_refused=refused,unreached=sorted(entries-calls.keys()),
                    cases=sorted(set.union(*calls.values())))
