"""Exercise producers together and require a successful K return per case."""
from pathlib import Path
import hashlib
import json
import os
import re
import runpy
import sys

group=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(group.parent/"oracle"))
import section
import runtime_calls
from run import run,laser,here,scratch,commands,compiler_pin
from groups import fragment,members
from assemble import assemble
from workspace import src

order=["bidi","itemize","prepare","paint","selection"]
witness_code='''
fn witness_test() {
    std::thread_local! {static DONE: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};}
    DONE.with(|done| {
        if !done.replace(true) {
            let t=std::thread::current();
            let name=t.name().unwrap_or("main").replace("/", "_");
            std::fs::write(std::path::Path::new(env!("TMPDIR")).join("per_test").join(name),b"").unwrap();
        }
    });
}
'''

def stage(engine):
    for name in order:
        runpy.run_path(str(here/name/"oracle/stage.py"))["stage"](engine)
    # tailored() goes straight to the separately linked CSS owner.
    css=scratch/"te_css/te_css.rs"
    needle="        static SEEN:"
    original=css.read_text()
    assert needle in original
    css.write_text(original.replace(needle,"        crate::witness_test();\n"+needle)+witness_code)
    run("rustc","--crate-type=rlib","--crate-name","te_css","--edition=2021","-O",
        "-L","native=.","-l","static=te_css","te_css/te_css.rs","-o","libte_css.rlib")
    for path in ("src/lines/tests.rs","tests/place_rule.rs","tests/css_text_and_shaping.rs"):
        assert (engine.parent/path).read_bytes()==(src/"text/engine"/path).read_bytes()

def check():
    paths=[here/"shared/flow.lsrk", here/"flow/whitespace.lsrk",here/"flow/items.lsrk"]
    for name in order:
        paths.extend(members(name))
    source=assemble()+"\n"+"\n".join(fragment(p) for p in paths)
    (scratch/"engine.lsrk").write_text(source)
    run(laser,"build","engine.lsrk","--target=native64","--release","--lean","--emit-abi","native")
    # Witness one completed ABI call on each test thread. The standard
    # harness uses the full module and test name for the thread name.
    binding=scratch/"native/engine.rs"
    text=binding.read_text()
    needle="LaserError::from_status(st)?;"
    assert needle in text
    witness=scratch/"per_test"
    witness.mkdir(exist_ok=True)
    for f in witness.iterdir(): f.unlink()
    binding.write_text(text.replace(needle,needle+'''
    crate::witness_test();
''')+witness_code)
    suites=section.integrate(dict(stage=stage))
    observed={p.name for p in witness.iterdir()}
    cases={}
    for name in ["src/lines/tests.rs","tests/place_rule.rs","tests/css_text_and_shaping.rs"]:
        body=(src/"text/engine"/name).read_text()
        prefix="lines::tests::" if name.startswith("src") else ""
        tests={prefix+t for t in re.findall(r'#\[test\]\s+fn (\w+)\(',body)}
        assert tests and not tests-observed,(name,tests-observed)
        cases[name]=sorted(tests)
    print("Combined suites",suites,{k:len(v) for k,v in cases.items()})
    info=dict(tests=suites,cases=cases,groups=order,compiler=compiler_pin(),commands=commands,
              source_sha256=hashlib.sha256(source.encode()).hexdigest())
    (scratch/"combined.json").write_text(json.dumps(info,indent=2)+"\n")

if __name__=="__main__": check()
