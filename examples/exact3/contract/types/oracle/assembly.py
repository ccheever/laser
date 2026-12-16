"""Combine the groups in launcher order without modifying a group's tree."""
import csv
import json
from pathlib import Path
import pieces
import re
import shutil

SYMBOL=re.compile(r"(?m)^(?:pub\s+)?(?:fn|record|sum|const|owner)\s+(\w+)")
IMPORT=re.compile(r'(?m)^from\s+"([^"]+)"\s+import\s+(\w+)[^\n]*\n?')
CALL=re.compile(r'\b((?:Ct[A-Z]|ct_|CT_)\w+)\s*\(')

def groups():
    rows=list(csv.DictReader(open("GROUPS.tsv"),delimiter="\t"))
    inventory=list(csv.DictReader(open("inventory.tsv"),delimiter="\t"))
    files={r["rust_path"]:int(r["rust_lines"]) for r in inventory}
    kinds={r["rust_path"]:r["kind"] for r in inventory}
    assert len(files)==len(inventory)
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
        if r["state"]=="done": assert table.is_file(),table
        if table.is_file():
            ledger=list(csv.DictReader(table.open()))
            claims=[entry["rust_path"] for entry in ledger]
            assert len(claims)==len(set(claims)) and set(claims)<=set(owned),name
            assert all(e["kind"]==kinds[e["rust_path"]] for e in ledger),name
            if r["state"]=="done":
                assert set(claims)==set(owned),name
                sources=set(production(name))
                # A lead row can include its shared storage provider.
                # Still require a local entry point in every lead row.
                if name=="lead": sources.update(production("shared"))
                for entry in ledger:
                    expected="replayed" if entry["kind"]=="test" else "complete"
                    assert entry["status"]==expected and int(entry["rung"])>=3,entry
                    implementations={Path(p) for p in entry["k_paths"].split()}
                    assert implementations and implementations<=sources,entry
                    if name=="lead":
                        assert any(p.parent==Path("lead") for p in implementations),entry
            assert all(int(e["rust_lines"])==files[e["rust_path"]] for e in ledger),name
        seen.update(owned)
    assert seen and seen==set(files)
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
    # The live syntax graph uses CsAstLease and CsExpandedView by
    # import. Its own build and test stage preserves those identities.
    return [p for p in sorted(folder.rglob("*.lsrk"))
            if p.parts[:2]!=("shared","live") and not {"vendor","oracle","tests","test","fixtures"}.intersection(p.parts)
            and not p.stem.startswith(("test_","tests_")) and p.stem not in ("tests","test")]

def sources(names):
    # Resolve imports by the actual declared name. A staged sibling can
    # be at a different path in the repository than in the build graph.
    ordered=[Path("shared.lsrk"),*production("shared"),Path("vendor/base/text.lsrk")]
    for group in names:
        ordered.extend(production(group))
    paths=list(dict.fromkeys(ordered))
    providers={}
    deps={}
    code={}
    for p in paths:
        code[p]=pieces.source(p)
        # The frozen schema and signature reader have different
        # module-local CtSignature records. Qualify the reader only
        # in the single-file build. Imports keep both public spellings.
        if p==Path("shared/signatures.lsrk"):
            code[p]=re.sub(r"\bCtSignature\b","CtSignatureRow",code[p])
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

def expansion_sources(work,code):
    # The checker input uses the syntax owner's public record types.
    # Leave that import graph intact. Qualify the second CtExpansion
    # only inside the flat root, as for CtSignature in sources().
    import expand_check
    path=Path("inputs/expansion.lsrk")
    imports,body=path.read_text().split("\n\n",1)
    deps=[expand_check.PROVIDER/name for name,_ in IMPORT.findall(imports)]
    assert deps and "CtInputExpansion" not in code
    for dep in deps:
        shutil.copy(dep,work)
    body=re.sub(r"(?m)^(?:  )+",lambda m:"\t"*(len(m[0])//2),body)
    body=re.sub(r"\bCtExpansion\b","CtInputExpansion",body)
    # Wasm treats public root functions as host exports. Arena loans
    # belong inside a K invocation, as in the sibling source tests.
    body,count=re.subn(r"(?m)^pub fn (ct_input_(?:ambiguous|expand)\()",r"fn \1",body)
    assert count==2
    return imports+"\n\n"+code+"\n"+body,[path,*deps]

def join(ctx,full=False):
    step=ctx.step("joined")
    names=groups()
    files,code=sources(names)
    if full or getattr(ctx,"providers",False):
        import providers
        code=providers.augment(code)
        files=files+providers.FILES
    if full:
        code,extra=expansion_sources(ctx.work,code)
        files.extend(extra)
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
    inventory={p["rust_path"]:(int(p["rust_lines"]),p["kind"])
               for p in csv.DictReader(open("inventory.tsv"),delimiter="\t")}
    observed={str(p.relative_to(ctx.rust)):p.read_bytes().count(b"\n")+1
              for p in (ctx.rust/"contract/types").rglob("*.rs")}
    assert observed=={p:n for p,(n,_) in inventory.items()},set(observed)^set(inventory)
    stage["files"]=len(observed)
    stage["lines"]=sum(observed.values())
    named=[g for g in groups() if g!="lead" and (Path(g)/"check.sh").is_file()]
    if not named: return
    mirror=ctx.work/"group_checks/examples/exact3/contract/types"
    shutil.copytree(ctx.root,mirror,ignore=shutil.ignore_patterns(".git","__pycache__","target"))
    for g in named:
        print("Running group",g,flush=True)
        shell='if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh" || exit 1; fi; source ./check.sh'
        (mirror/g/"evidence.json").unlink(missing_ok=True)
        output=ctx.run("bash","-c",shell,"./check.sh",cwd=mirror/g)
        (ctx.work/(g+".log")).write_text(output)
        evidence=mirror/g/"evidence.json"
        # Require the check to produce its own current evidence. The
        # checkout may contain results for an earlier compiler pin.
        data=json.loads(evidence.read_text())
        for key in ("rust_pin","compiler_pin","compiler_sha256"):
            assert data[key]==ctx.report[key],(g,key,data[key],ctx.report[key])
        stage[g]={"passed":True,"script":ctx.sha(Path(g)/"check.sh"),
                  "coverage":ctx.sha(Path(g)/"coverage.csv"),
                  "evidence":ctx.sha(evidence)}
        print("Passed",g,output.splitlines()[-1][:140] if output else "")


def replay_joined(ctx):
    """Call the uninstrumented joined Wasm library before any leaf build."""
    info = ctx.step("joined_wasm_calls")
    runner = ctx.root / "oracle/direct.js"
    info["runner"] = ctx.sha(runner)
    for group, prefix in (("algebra", "ag"), ("events", "ev"), ("routes", "routes"), ("collections", "collections"), ("data", "data"), ("checks", "checks"), ("calls", "calls"), ("patterns", "patterns"), ("components", "components"), ("facts", "facts"), ("holes", "holes"), ("driver", "driver")):
        vectors = ctx.root / group / "oracle/vectors.tsv"
        result = json.loads(ctx.run("node", runner, "ct.wasm", prefix, vectors))
        assert result["operations"] and result["vectors"] == len(vectors.read_text().splitlines())
        info[group] = dict(result, sha256=ctx.sha(vectors))
        print("Joined Wasm", group, result["vectors"])
