"""Combine the groups in launcher order without modifying a group's tree."""
import csv
from pathlib import Path
import pieces
import re
import shutil

SYMBOL=re.compile(r"(?m)^(?:pub\s+)?(?:fn|record|sum|const|owner)\s+(\w+)")
IMPORT=re.compile(r'(?m)^from\s+"([^"]+)"\s+import\s+(\w+)[^\n]*\n?')
CALL=re.compile(r'\b((?:Ct[A-Z]|ct_|CT_)\w+)\s*\(')

def groups():
    rows=list(csv.DictReader(open("GROUPS.tsv"),delimiter="\t"))
    files={r["rust_path"]:int(r["rust_lines"]) for r in csv.DictReader(open("inventory.tsv"),delimiter="\t")}
    seen=set()
    names=[]
    for r in rows:
        name=r["group"]
        assert re.fullmatch("[a-z0-9_]+",name) and name not in names,name
        needs=[] if r["needs"]=="-" else r["needs"].split(",")
        assert set(needs)<=set(names),(name,needs)
        assert r["ready"] in ("yes","no") and r["state"] in ("done","lead","open")
        names.append(name)
        owned=r["paths"].split(",")
        assert len(set(owned))==len(owned) and not seen.intersection(owned),name
        assert 800<=sum(files[p] for p in owned)<=6000,name
        table=Path("coverage.csv") if name=="lead" else Path(name,"coverage.csv")
        if table.is_file():
            ledger=list(csv.DictReader(table.open()))
            claims=[entry["rust_path"] for entry in ledger]
            assert len(claims)==len(set(claims)) and set(claims)<=set(owned),name
            if name=="lead": assert set(claims)==set(owned)
            assert all(int(e["rust_lines"])==files[e["rust_path"]] for e in ledger),name
        seen.update(owned)
    assert seen==set(files) and len(files)==67
    return names

def production(name):
    folder=Path(name)
    manifest=folder/"sources.txt"
    if manifest.exists():
        paths=[folder/l.strip() for l in manifest.read_text().splitlines()
               if l.strip() and not l.lstrip().startswith("#")]
        for p in paths:
            assert p.is_file() and p.suffix==".lsrk" and p.resolve().is_relative_to(Path.cwd()),p
        return paths
    return [p for p in sorted(folder.rglob("*.lsrk"))
            if not {"vendor","oracle","tests","test","fixtures"}.intersection(p.parts)
            and not p.stem.startswith(("test_","tests_")) and p.stem not in ("tests","test")]

def sources(names):
    # Resolve imports by the actual declared name. A staged sibling can
    # be at a different path in the repository than in the build graph.
    ordered=[Path("shared.lsrk"),Path("vendor/base/text.lsrk")]
    for group in names:
        ordered.extend(production(group))
    paths=list(dict.fromkeys(ordered))
    providers={}
    deps={}
    code={}
    for p in paths:
        code[p]=pieces.source(p)
        for symbol in SYMBOL.findall(code[p]):
            if symbol in providers:
                raise ValueError(f"duplicate {symbol} in {providers[symbol]} and {p}")
            providers[symbol]=p
    for p,s in code.items():
        deps[p]=[]
        for mod,key in IMPORT.findall(s):
            if key not in providers:
                raise ValueError(f"{p} needs {key} from {mod}, missing production source")
            deps[p].append(providers[key])
        body=re.sub(r'b?"(?:\\.|[^"\\])*"|//[^\n]*','',s)
        for key in CALL.findall(body):
            if key not in providers:
                raise ValueError(f"{p} calls undefined {key}")
            if providers[key]!=p:
                deps[p].append(providers[key])
    result=[]
    visiting=set()
    def visit(p):
        if p in result: return
        if p in visiting: raise ValueError(f"cyclic module dependency at {p}")
        visiting.add(p)
        for child in deps[p]: visit(child)
        visiting.remove(p)
        result.append(p)
    for p in paths: visit(p)
    return result,"\n".join(IMPORT.sub("",code[p]) for p in result)

def join(ctx):
    step=ctx.step("joined")
    names=groups()
    files,code=sources(names)
    step["inputs"]={str(p):ctx.sha(p) for p in files+pieces.inputs()}
    step["landed"]=[n for n in names if production(n)]
    (ctx.work/"ct.lsrk").write_text(code)
    (ctx.work/"combined").mkdir()
    for target,args,output in [("native",[],["--static-lib","libjoined.a","--emit-abi","combined"]),
                               ("wasm32",["--target=wasm32"],["-o","ct.wasm"])]:
        step[target]=ctx.verify("ct.lsrk",*args)
        ctx.run(ctx.laser,"build","ct.lsrk","--lean","--release",*args,*output)
        print("Joined",target,step["landed"],step[target])
    return step

def group_checks(ctx):
    stage=ctx.step("group_checks")
    # Checks can regenerate their own evidence. Run them in a scratch
    # copy so the original remains under the group writer's control.
    named=[g for g in groups() if g!="lead" and (Path(g)/"check.sh").is_file()]
    if not named: return
    mirror=ctx.work/"group_checks/examples/exact3/contract/types"
    shutil.copytree(ctx.root,mirror,ignore=shutil.ignore_patterns(".git","__pycache__","target"))
    for g in named:
        print("Running group",g,flush=True)
        shell='if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh" || exit 1; fi; source ./check.sh'
        output=ctx.run("bash","-c",shell,"./check.sh",cwd=mirror/g)
        (ctx.work/(g+".log")).write_text(output)
        stage[g]={"passed":True,"script":ctx.sha(Path(g)/"check.sh")}
        print("Passed",g,output.splitlines()[-1][:140] if output else "")
