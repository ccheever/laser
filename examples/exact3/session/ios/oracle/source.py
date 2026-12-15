from pathlib import Path
import re

# Only join reachable declarations. In particular, UTF-8 validation does
# not need the large case tables. Preserve each declaration byte for byte.
def joined(validate=False,plan=False,registry=False):
    declarations={}
    vendor=Path("vendor")
    plan_files=list(map(Path,Path("design/order").read_text().splitlines()))
    # These providers have their own link order, not the local ABI.
    providers=set(map(Path,Path("oracle/providers").read_text().splitlines()))
    if validate and not plan and not registry:
        for p in sorted(providers):
            actual=Path("../..")/p.relative_to(vendor)
            assert p.read_bytes()==actual.read_bytes(),p
    paths=plan_files if plan else sorted(p for p in vendor.rglob("*.lsrk")
        if p.relative_to(vendor).parts[0]!="plan" and p not in providers)
    for p in paths:
        if validate:
            rel=p.relative_to(vendor)
            src=Path("../..")/rel
            if rel.parts[0]=="base":
                src=Path("../../base/snapshot",*rel.parts[1:])
            assert src.read_bytes()==p.read_bytes(),f"changed vendor file: {p}"
            print("verified",p,flush=True)
        body=re.sub(r'^from .*\n','',p.read_text(),flags=re.M)
        starts=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|sum|record|owner) (\w+)',body,re.M))
        for i,m in enumerate(starts):
            end=starts[i+1].start() if i+1<len(starts) else len(body)
            assert m[1] not in declarations
            declarations[m[1]]=body[m.start():end]
    own="\n".join(p.read_text() for p in sorted(Path.cwd().glob("*.lsrk")))+"\n"
    if plan: own=Path("design/plan.lsrk").read_text()+"\n"
    if registry: own=Path("registry/registry.lsrk").read_text()+Path("registry/launch.lsrk").read_text()+"\n"
    names=set()
    todo=[own]
    while todo:
        for key in set(re.findall(r'\b\w+\b',todo.pop())) & declarations.keys() - names:
            names.add(key)
            todo.append(declarations[key])
    return "\n".join(value for key,value in declarations.items() if key in names)+"\n"+own
