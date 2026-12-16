"""Exercise each frozen declaration, then pass every importable record across files."""
from pathlib import Path
import json
import os
import re
import subprocess

from laser_tests import complete
from join import schema, headers


def experiment(work):
    work.mkdir(exist_ok=True,parents=True)
    source=Path("types.lsrk").read_text()
    fields=schema()
    (work/"fields.lsrk").write_text(fields)
    decls=re.findall(r"(?m)^(pub )?(record|sum) (P3\w+):\n((?:\t[^\n]+\n)+)",source)
    rows={}
    public=[]
    for visible,kind,name,body in decls:
        def attempt(module):
            (work/"probe.lsrk").write_text(
                f'from "{module}.lsrk" import {name}\npub fn echo_value(x: {name}) -> {name}:\n\treturn x\n')
            p=subprocess.run([os.environ["LASER"],"check","probe.lsrk"],cwd=work,
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            if p.returncode==0:
                return "ok"
            clean=p.stdout.replace(str(work)+"/","")
            failure=next((s for s in clean.splitlines() if "LSR0203" in s or "K line" in s),None)
            if not failure or p.returncode not in (1,2):
                raise RuntimeError((p.returncode,clean[:500]))
            return failure
        present=attempt("fields")
        if visible:
            promoted=present
        else:
            # Only the one declaration under test changes, in scratch only.
            src=fields.replace(f"\n{kind} {name}:",f"\npub {kind} {name}:")
            assert src!=fields
            (work/"expose.lsrk").write_text(src)
            promoted=attempt("expose")
        rows[name]=dict(kind=kind,frozen=present,public_probe=promoted)
        if present=="ok":
            assert kind=="record"
            public.append((name,re.findall(r"\t(\w+):",body)))
    expected={"P3Span","P3Result","P3Pair","P3PartPair","P3StepReport"}
    assert {name for name,_ in public}==expected
    # Prove the five integer headers can travel without importing the rest of the graph.
    (work/"fields.lsrk").write_text(headers())
    header='from "fields.lsrk" import '+", ".join(name for name,_ in public)
    relay=[header]
    names=[]
    tests=[]
    for index,(name,members) in enumerate(public):
        fn=f"p3_relay_{index}"
        names.append(fn)
        relay.append(f"pub fn {fn}(value: {name}) -> {name}:\n\treturn value")
        args=", ".join(f"{f}: {i+11}" for i,f in enumerate(members))
        cond=" and ".join(f"r.{f}=={i+11}" for i,f in enumerate(members))
        tests.append(f"pub fn test_p3_relay_{index}() -> bool:\n\tlet r={fn}({name}({args}))\n\treturn {cond}")
    (work/"relay.lsrk").write_text("\n".join(relay)+"\n")
    imports='from "relay.lsrk" import '+", ".join(names)
    tests.append("@export_abi\npub fn p3_replay() -> u32:")
    tests.extend(f"\tif not test_p3_relay_{i}(): return {i+1}" for i in range(len(public)))
    tests.append("\treturn 0")
    (work/"consumer.lsrk").write_text("\n".join([header,imports,*tests])+"\n")
    def invoke(*args):
        return json.loads(subprocess.check_output([os.environ["LASER"],*args],cwd=work,text=True))
    result=complete(invoke("test","consumer.lsrk","--native-timeout-ms","3600000","--json"),"consumer.lsrk")
    assert result["ok"] and result["passed"]==len(public)
    proofs={}
    for arch in ("native64","wasm32"):
        proof=invoke("verify","consumer.lsrk","--target="+arch,"--lean","--json")
        assert proof["ok"] and proof["lean_certify_ok"]
        proofs[arch]=[proof["lean_approved_sites"],proof["lean_total_sites"]]
    subprocess.run([os.environ["LASER"],"build","consumer.lsrk","--target=wasm32","--release",
                    "--lean","-o","suite.wasm"],cwd=work,check=True)
    subprocess.run(["node",Path("oracle/wasm.mjs").resolve()],cwd=work,check=True)
    return dict(wasm_calls=len(public),records=sum(v["kind"]=="record" for v in rows.values()),sums=sum(v["kind"]=="sum" for v in rows.values()),
                tests=result["passed"],arms=result["arms"],proofs=proofs,
                checks="laser check probe.lsrk per declaration, laser test consumer.lsrk, laser verify consumer.lsrk --lean per target",
                declarations=rows)


if __name__=="__main__":
    from check import wasm_linker
    wasm_linker()
    result=experiment(Path(os.environ["P3_BUILD"])/"imports")
    Path("imports.json").write_text(json.dumps(result,indent=2)+"\n")
    print({k:v for k,v in result.items() if k!="declarations"})
