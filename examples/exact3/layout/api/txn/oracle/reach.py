"""Optional per-function diagnostic over the actual replay from check.sh."""
import loans
import json, os, re, subprocess
from pathlib import Path

out=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"txn"
work=out/"reach"
work.mkdir(exist_ok=True)
src=(out/"wasm.lsrk").read_text()
cases=src.count("pub fn test_")
owned={}
loans.stage(work,Path("../shared"),src)
for name in Path("SOURCES").read_text().split()+list(map(str,loans.paths())):
    body=loans.transaction_body(Path(name).read_text())
    assert src.count(body)==1,name
    for fn in re.findall(r"(?m)^(?:pub )?fn (\w+)\(",body):
        assert fn not in owned
        owned[fn]=name
(work/"calls.lsrk").write_text(src)
def run(*args):
    return subprocess.check_output(args,cwd=work,text=True)
result=run(os.environ["LASER"],"build","calls.lsrk","--target=native64","--release","--lean",
           "--static-lib","libcalls.a","--emit-abi",".","--json")
assert json.loads(result)["ok"]
# Count entries in a separate diagnostic C copy. Neither compiler output
# used by the gate nor the uninstrumented release builds are edited.
def record(match):
    fn=match[1]
    if fn not in owned: return match[0]
    return match[0]+f'\n    static int seen; if (!seen++) puts("{fn}");'
c=(work/"calls.c").read_text()
c=re.sub(r"(?m)^(?:static )?uint32_t laser_(\w+)\([^\n]*\) \{$",record,c)
driver=f"""
int main(void) {{
    for (uint32_t i=0; i<{cases}; ++i) {{
        bool ok=false;
        if (laser_la_txn_replay(i,&ok) || !ok) return 1;
    }}
    return 0;
}}
"""
(work/"observed.c").write_text("#include <stdio.h>\n"+c+driver)
run("clang","-std=c11","-O0","-fno-strict-aliasing","-ffp-contract=off","-fno-fast-math",
    "observed.c","libcalls.a","-lm","-o","observed")
hits=set(run(work/"observed").splitlines())
assert hits<=owned.keys()
rows=["source\tfunction\treplay_entered"]
rows.extend(f"{file}\t{name}\t{int(name in hits)}" for name,file in owned.items())
(out/"reach.tsv").write_text("\n".join(rows)+"\n")
print(cases,"cases,",len(hits),"of",len(owned),"functions entered")
print("Absent from direct replay:",sorted(owned.keys()-hits))
