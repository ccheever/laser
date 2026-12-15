"""Publish counts only after every independent check succeeded."""
import csv
import hashlib
import json
import os
import platform
import re
import subprocess
from pathlib import Path

group=Path(__file__).resolve().parents[1]
def match(file,pattern):
    return tuple(map(int,re.search(pattern,Path(file+".log").read_text()).groups()))
def cargo_tests(file):
    log=Path(file+".log").read_text()
    assert "FAILED" not in log and "test result: ok." in log
    return sum(map(int,re.findall(r"test result: ok\. (\d+) passed",log)))

approved,total,residual=match("build",r"(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual")
assert total==approved+residual and match("wasm",r"LEAN (\d+)/(\d+)")==(approved,total)
tests,total_tests_listed=match("test",r"(\d+)/(\d+) passed")
assert "Native -O3 == ASan/UBSan == Pilot" in Path("test.log").read_text()
calls,windows=match('replay',r'Wasm matched (\d+) calls and (\d+) windows')
resumed,=match('replay',r'Resumed (\d+) checkpointed calls')
assert 0<resumed<calls
regressions,=match('regressions',r'Matched (\d+) audit regressions')
assert regressions>=14
files,snapshot=match("base",r"(\d+) files match (\d+), copied 0")
assert files>0
scale={}
for line in Path("scale.log").read_text().splitlines():
    label,entry,n,*fields=line.split()
    assert label=="Scale"
    scale.setdefault(entry,[]).append(dict(n=int(n),**{x:int(y) for x,y in (f.split("=") for f in fields)}))
assert len(scale)==7 and all([x["n"] for x in rows]==[250,500,1000,2000,4000] for rows in scale.values())
assert 'Rejected tool success without progress' in Path('drivers.log').read_text()
limits,=match('replay',r'Capacity checks (\d+)')
assert tests==total_tests_listed==calls+(group/'oracle/replay.lsrk').read_text().count('pub fn test_') and windows*5==Path('clauses.bin').stat().st_size
assert limits>calls and (group/'oracle/capacity.sha256').read_text().strip() in Path('replay.log').read_text()
seen,distinct=match('harvest',r'harvest (\d+) parser calls (\d+) distinct')
assert match('corpus',r'Full corpus matched (\d+)')==(distinct,)
seeded,designed=match('semantic',r'Semantic mutations refused (\d+) of (\d+)')
assert seeded==designed and designed>0
syntax=cargo_tests('capture')
dependent=cargo_tests("contract-validate")
assert syntax==cargo_tests("contract-syntax")>0 and dependent>0
total_tests=syntax+dependent
byte_inputs,invalid=match("bytes",r"Byte inputs (\d+) invalid (\d+)")
assert byte_inputs>=1000000 and 0<invalid<byte_inputs
panics=Path("panics.log").read_text().count("Matched panic")
assert panics>0
entries=Path("entries").read_text().splitlines()
generated={entry:int(n) for entry,n in re.findall(r"Matched (\w+) (\d+)",Path("generated.log").read_text())}
assert entries and sorted(entries)==sorted(generated) and min(generated.values())>=1000000
for entry in entries:
    assert Path(f"skip-{entry}.log").read_text().startswith(f"Mismatch {entry} ")
    assert Path(f"fallback-{entry}.log").read_text().startswith(f"No K call {entry} ")
mutations=[]
for source in (group/"sources.txt").read_text().splitlines():
    with open(f'faults/mutations/{source}.tsv') as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==1 and rows[0]['result']=='refused',rows
    changes=rows[0]
    mutations.append({k:changes[k] for k in ['file','line','was','became']})
# A compiler or harness error is not a rejection of a seeded fault.
changed=list(Path("faults/changes").glob("*/compare.log"))
assert len(changed)==len(mutations)+1,len(changed)
assert sum("Wasm matched" in f.read_text() and "AssertionError" not in f.read_text()
           and "RuntimeError" not in f.read_text() for f in changed)==1
for f in changed:
    log=f.read_text()
    assert "AssertionError" in log or "RuntimeError" in log or "Capacity checks" in log,log[-500:]

result={
    "compiler_pin":os.environ["K_PIN"], "exact3_pin":os.environ["EXACT3_PIN"],
    "rustc":subprocess.check_output(["rustc","--version"],text=True).strip(),
    "host":platform.platform(),
    "base":{"files":files,"snapshot":f"{snapshot:03}"},
    "module_sha256":hashlib.sha256(Path("joined.lsrk").read_bytes()).hexdigest(),
    "rungs":{
        "1":{"commands":[line for line in (group/"check.sh").read_text().splitlines() if '"$LASER" build' in line],
             "approved":approved,"sites":total,"residual":residual},
        "2":{"commands":["export CARGO_PROFILE_RELEASE_LTO=off","cargo build --offline --locked --release -p contract-syntax","./clauses",
                        "python3 oracle/harvest.py","source oracle/diff.sh","python3 oracle/corpus.py",
                        "python3 oracle/frozen.py","node oracle/wasm.js","laser test tests.lsrk",
                        "source oracle/generate.sh","./regressions","python3 oracle/bypasses.py",
                        "./scale","./generate 1000000","source oracle/mutate.sh","python3 oracle/semantic.py"],
             "harvest_tests":syntax,"parser_calls":seen,"distinct_parser_sources":distinct,
             "focused_sources":len(Path('expected').read_bytes().splitlines()),
             "byte_inputs":byte_inputs,"invalid_utf8":invalid,"panics":panics,
             "generated":generated,"skips_rejected":len(entries),"fallbacks_rejected":len(entries),
             "tool_stall_rejected":True,"audit_regressions":regressions,"scale":scale,
             "wasm_step_calls":calls,"checkpoint_resumes":resumed,
             "tests":tests,"trace_calls":calls,"clause_windows":windows,
             "wasm_calls":calls+windows,"wasm_capacity":limits,
             "mutations_refused":len(mutations)+seeded,"semantic_seeds":seeded,
             "kmutate_files":len(mutations),"mutations":mutations},
        "3":{"commands":["source oracle/adapter/run.sh",
                         "cargo test --offline --locked --no-fail-fast -p contract-syntax",
                         "cargo test --offline --locked --no-fail-fast -p contract-validate"],
             "contract-syntax":syntax,"contract-validate":total_tests-syntax}
    }
}
Path("evidence.json").write_text(json.dumps(result,indent=2)+"\n")
print('Evidence',tests,'three-arm tests,',len(mutations)+seeded,'faults rejected,',total_tests,'integrated tests')
