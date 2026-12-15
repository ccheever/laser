"""Replay the committed vectors from the current kmutate copy."""
from pathlib import Path
import os, re, subprocess, sys

root=Path.cwd()
lead=Path(os.environ["PLAN_SHARED"])
laser=os.environ["LASER"]
target=Path(sys.argv[1]).stem
cases={
    "bytecode":"roster",
    "generate":"generate schema",
    "number":"numbers numeric",
    "asm":"emit labels capacity sugar retry writer",
    "patch":"labels sugar retry writer",
    "page":"keys views paged pages",
    "unsettled":"reads cuts walks orders frames",
    "decode":"checks steps paged cursor",
    "check_code":"checks paged cursor",
    "layout":"steps checks emit generate",
    "owner":"",
}[target].split()

def join(folder,names):
    return "\n".join((folder/(name+".lsrk")).read_text() for name in names.split())

def run(*cmd):
    subprocess.run(cmd,check=True)

def replay():
    if target=="number":
        source=join(root,"vendor/base/number number oracle/numbers")
    elif target=="bytecode":
        source=join(root,"bytecode oracle/replay")
    else:
        source=join(lead,"vendor/base/text types entry reader writer")+join(root,"patch layout decode asm")
        if target=="owner":
            Path("probe.lsrk").write_text(source+join(root,"owner"))
            run(laser,"build","probe.lsrk","--owner","PlanCodeAssembler","--release","--lean",
                "--emit-abi","bindings","--static-lib","libprobe.a")
            os.environ["PLAN_OWNER"]=str(next(Path("bindings").glob("*.rs")).resolve())
            run(os.environ.get("RUSTC","rustc"),"--edition=2021","oracle/owner.rs","-L.","-lstatic=probe","-o","test_owner")
            run("./test_owner")
            return
        source+=join(root,"check_code unsettled page generate oracle/replay oracle/graph oracle/pages oracle/limits")
    # Keep all implementation bodies. Drop unrelated test cases and their
    # large literals to keep the sanitizer builds affordable.
    source=re.sub(r"(?m)^pub fn test_plan_code_(\w+)\([^\n]*\n(?:\t[^\n]*\n)+",
                  lambda m:m[0] if m[1] in cases else "",source)
    if target=="bytecode":
        source=source.split("fn plan_code_same")[0]
    assert set(re.findall(r"pub fn test_plan_code_(\w+)\(",source))==set(cases)
    if target=="decode":
        # A broken binary search can hang on a nonempty page list. Test
        # the empty-list guard first and stop on the first failure.
        source=source.replace("pub fn test_plan_code_", "fn plan_code_probe_")
        source+="\npub fn test_plan_code_decoder() -> bool:\n\tfacets no_gc, fuel\n"
        for name in cases:
            source+="\tif not plan_code_probe_"+name+"(): return false\n"
        source+="\treturn true\n"
    constants=""
    for path in Path("oracle/vectors").glob("*.bin"):
        name="PLAN_CODE_"+path.stem.upper()
        if name in source and path.stem!="layout":
            constants+='const '+name+': Slice[u8]=b"'+''.join('\\x%02x'%x for x in path.read_bytes())+'"\n'
    Path("replay.lsrk").write_text(constants+source)
    run(laser,"test","replay.lsrk","--json")

replay()
