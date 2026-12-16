"""Check the full inventory, import graph, native join and individual groups."""
import csv
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

import run
import links

root = Path.cwd()
work = run.work / 'joined'
work.mkdir(exist_ok=True)
info = run.evidence["joined"] = dict(commands=[], groups={})


def groups():
    with open("GROUPS.tsv") as stream:
        table = csv.DictReader(stream, delimiter="\t")
        assert table.fieldnames == ["group", "paths", "needs", "ready", "state"]
        entries = list(table)
    # Keep unstarted work visible even without the reference tree.
    lead = {p for g in entries if g["state"]=="lead" or g["group"]=="core"
            for p in g["paths"].split(",")}
    with Path("pending.csv").open() as stream:
        ledger = list(csv.DictReader(stream))
    for row in ledger:
        assert row["rust_path"] not in lead and row["rung"]=="0"
        assert row["status"]=="untouched" and not row["k_paths"]
    for g in entries:
        assert re.fullmatch("[a-z0-9_]+", g["group"])
        path = Path(g["group"], "coverage.csv")
        if not path.exists():
            continue
        with path.open() as stream:
            table = csv.DictReader(stream)
            assert table.fieldnames == "rust_path rust_lines kind status rung k_paths notes".split(), path
            for row in table:
                assert row["rust_path"] in g["paths"].split(","), (path,row["rust_path"])
                ledger.append(row)
    assert len(ledger) == 110, f"expected 110 coverage rows, found {len(ledger)}"
    paths = {r["rust_path"]: int(r["rust_lines"]) for r in ledger}
    assert len(paths) == 110 and sum(paths.values()) == 50452
    order, assigned = [], []
    for row in entries:
        g = row["group"]
        assert re.fullmatch("[a-z0-9_]+", g) and g not in order
        assert row["needs"] == "-" or set(row["needs"].split(",")) <= set(order), g
        assert row["ready"] in ("yes", "no") and row["state"] in ("open", "lead", "done")
        members = row["paths"].split(",")
        assert 800 <= sum(paths[p] for p in members) <= 6000, g
        assigned.extend(members)
        order.append(g)
        info["groups"][g] = "pending"
    assert sorted(assigned) == sorted(paths)
    if run.reference is not None:
        rust = run.reference / "file-host"
        assert sorted(str(p.relative_to(rust.parent.parent)) for p in rust.rglob("*.rs")) == sorted(paths)
        for p,n in paths.items():
            assert (rust.parent.parent/p).read_bytes().count(b"\n")+1 == n, p
    return order


def records():
    schema = Path("types.lsrk").read_text()
    shutil.copyfile("types.lsrk", work/"types.lsrk")
    declarations = re.findall(r'^pub record (\w+):\n((?:\t.*\n)+)', schema, re.M)
    names = [name for name,_ in declarations]
    assert len(names) == len(set(names)) == schema.count("pub record ") > 0
    header = 'from "types.lsrk" import '+', '.join(names)
    provider, probe, functions = [header], [header], []
    count = 0
    for name,body in declarations:
        fields = re.findall(r'\t(\w+): (\w+)',body)
        assert len(fields) == body.count(':') and fields
        args = ', '.join(f'{key}: {i+1}' for i,(key,_) in enumerate(fields))
        checks = ' and '.join(f'r.{key}=={i+1}' for i,(key,_) in enumerate(fields))
        count += len(fields)
        new, valid = "new_"+name.lower(), "valid_"+name.lower()
        functions.extend([new, valid])
        provider.append(f'pub fn {new}() -> {name}:\n\treturn {name}({args})')
        provider.append(f'pub fn {valid}(r: {name}) -> bool:\n\treturn {checks}')
        probe.append(f'@export_abi\npub fn test_fh_import_{name.lower()}() -> bool:\n'
                     f'\tlet r={new}()\n\treturn {checks} and {valid}({name}({args}))\n')
    (work/"provider.lsrk").write_text("\n".join(provider)+"\n")
    probe.insert(1,'from "provider.lsrk" import '+', '.join(functions))
    run.run("joined",run.laser,"check","types.lsrk",cwd=work)
    (work/"records.lsrk").write_text("\n".join(probe))
    result = json.loads(run.run("joined",run.laser,"test","records.lsrk","--json",cwd=work))
    assert result["ok"] and result["passed"] == len(names)
    assert set(result["arms"]) == {"native-o3","native-asan-ubsan","pilot"}
    info.update(imported=len(names),fields=count,arms=result['arms'],record_calls=len(functions))
    return names


def group_files(g):
    directory = Path(g)
    order = directory/"join.txt"
    if not order.is_file():
        return sorted(p for p in directory.glob("*.lsrk")
                      if not p.stem.startswith(("test_", "replay", "standin")) and not p.stem.endswith("_tests"))
    files = []
    for s in order.read_text().splitlines():
        s = s.strip()
        if not s or s.startswith("#"):
            continue
        p = Path(s)
        assert not p.is_absolute() and ".." not in p.parts and p.suffix==".lsrk", (g,s)
        if p.parts[0] != "vendor":
            p = directory/p
        if not p.is_file():
            raise FileNotFoundError(f"{g}/join.txt lists missing file {p}")
        files.append(p)
    return files


def join(order, names):
    files = []
    for g in order:
        for p in group_files(g):
            if p not in files:
                files.append(p)
    # A later group can request the full provider of constants used in core.
    # Keep relative order within each partition, with all providers first.
    files.sort(key=lambda p: p.parts[0] != "vendor")
    info["sources"] = list(map(str,files))
    imports = []
    blocks = []
    # Core borrows just the constants unless another provider needs a whole module.
    for f in ["vendor/web/types.lsrk","vendor/api/store.lsrk"]:
        if Path(f) not in files:
            blocks.extend(line for line in Path(f).read_text().splitlines() if line.startswith("const "))
    offsets = {}
    start = 2 + len(blocks)
    for p in files:
        src = p.read_text()
        src = re.sub(r'^from "(?:.*/)?types\.lsrk" import Fh.*$', '', src, flags=re.M)
        def imported(m):
            if m[0] not in imports: imports.append(m[0])
            return ""
        src=re.sub(links.IMPORT,imported,src,flags=re.M)
        if re.search(r'^from "',src,re.M):
            raise ValueError(f"{p} needs its providers listed first in join.txt")
        offsets[str(p)] = [start, start+src.count("\n")]
        start += src.count("\n")+1
        blocks.append(src)
    (work/"lines.json").write_text(json.dumps(offsets,indent=2)+"\n")
    body = "\n".join(blocks)
    used = set(re.findall(r'\bFh\w+\b',re.sub(r'//.*','',body)))
    header = 'from "types.lsrk" import '+', '.join(n for n in names if n in used)
    if imports:
        header+='\n'+'\n'.join(imports)
        offsets={p:[i+len(imports),j+len(imports)] for p,(i,j) in offsets.items()}
        (work/"lines.json").write_text(json.dumps(offsets,indent=2)+"\n")
    joined = header+'\n'+body+'\n'
    decl = re.findall(r"^(?:pub )?(?:const|record|fn|sum|owner) (\w+)",joined,re.M)
    dup = sorted({name for name in decl if decl.count(name)>1 or name in names})
    assert not dup, f"duplicate declarations {dup}"
    calls = set(re.findall(r'\b(fh_\w+)\(',re.sub(r'//.*','',joined)))
    decl.extend(n for line in imports for n in line.split(' import ')[1].split(', '))
    assert not calls-set(decl), f"missing callees {sorted(calls-set(decl))}"
    (work/"joined.lsrk").write_text(joined)
    info['sha256'],info['modules']=links.stage(joined,work)
    proof = json.loads(run.run("joined",run.laser,"verify","joined.lsrk","--lean","--json",cwd=work))
    assert proof["ok"] and proof["lean_certify_ok"] and proof["counterexamples"]==0, proof
    info.update(approved=proof["lean_approved_sites"],residual=proof["lean_total_sites"]-proof["lean_approved_sites"])
    run.run("joined",run.laser,"build","joined.lsrk","--release","--lean","--emit-abi",".","--static-lib","libjoined.a",cwd=work)
    print("Native join",len(files),"sources,",info["imported"],"shared records,",info["fields"],"fields",flush=True)


def group_check(g):
    # Keep group-generated evidence in scratch so the lead never edits another writer's files.
    dest = root
    env = dict(os.environ, FH_SWEEP_DIR=str(run.target))
    import verified
    ours=g=='core' or Path(g,'oracle/adapter/cases.py').is_file()
    reuse=(ours and os.environ.get('FH_RESUME')=='1'
           and os.environ.get('FH_FORCE_MUTATIONS')!='1' and verified.valid(g))
    if not ours:
        dest = work/"checks"/g/"file-host"
        if dest.exists():
            shutil.rmtree(dest)
        shutil.copytree(root,dest,ignore=shutil.ignore_patterns("__pycache__"))
        env["CARGO_TARGET_DIR"] = str(run.target/"file_host_groups"/g)
        Path(env["CARGO_TARGET_DIR"]).mkdir(parents=True,exist_ok=True)
    log = work/(g+".log")
    if reuse:
        print("Verified unchanged inputs and evidence",g,flush=True)
    else:
        print("Running",g+"/check.sh",flush=True)
        with log.open('w') as stream:
            code = subprocess.call(["./check.sh"],cwd=dest/g,stdout=stream,stderr=subprocess.STDOUT,env=env)
        if code:
            raise RuntimeError(f"{g}/check.sh exited {code}\n"+log.read_text()[-3000:])
    return dest/g/"evidence.json",reuse


def record_group(g,record,reuse):
    if reuse:
        info.setdefault("reused",[]).append(g)
    else:
        info["commands"].append("cd $CRATE/"+g+" && ./check.sh")
    assert record.is_file(),record
    result = json.loads(record.read_text())
    if result.get("failure"):
        raise RuntimeError(f"{g} reported {result['failure']}")
    info.setdefault("group_evidence", {})[g] = hashlib.sha256(record.read_bytes()).hexdigest()
    info["groups"][g] = "passed"
    if g == 'core':
        core = json.loads(Path("core/evidence.json").read_text())
        assert not core.get("failure")
        run.evidence.update(core)


def combined(build_only):
    order = groups()
    (work/"lines.json").unlink(missing_ok=True)
    errors = []
    try:
        join(order, records())
        if Path("checks/seams.py").exists():
            run.run("joined",sys.executable,"-B","checks/seams.py",work,cwd=root)
            info["targets"]=json.loads((work/"targets.json").read_text())
    except Exception as e:
        context = ""
        if (work/"lines.json").exists():
            lines = json.loads((work/"lines.json").read_text())
            sites = re.findall(r"(?:K line |: line |Error line |joined\.lsrk:)(\d+)",str(e))
            for at in dict.fromkeys(sites):
                for file,(lo,hi) in lines.items():
                    if lo<=int(at)<=hi:
                        context += f"{file}:{int(at)-lo+1} "
        errors.append("native join: "+context+str(e))
        print(errors[-1],file=sys.stderr,flush=True)
    if not build_only:
        # All published groups are standalone. They use separate Cargo
        # targets. Collect results in ledger order even on parallel runs.
        jobs=int(os.environ.get("FH_JOBS","1"))
        assert 1<=jobs<=4
        with ThreadPoolExecutor(max_workers=jobs) as workers:
            tasks={g:workers.submit(group_check,g) for g in order
                   if Path(g,"check.sh").is_file()}
            for g in order:
                if g not in tasks:
                    if group_files(g):
                        errors.append(f"{g} has K sources but no check.sh")
                    continue
                try:
                    record_group(g,*tasks[g].result())
                except Exception as e:
                    info["groups"][g] = "failed"
                    errors.append(str(e))
                    print(errors[-1],file=sys.stderr,flush=True)
        if not errors:
            for g in order:
                if g!="core" and info["groups"][g]=="passed":
                    run.run("joined",sys.executable,"-B","checks/trace.py",g,cwd=root)
    if errors:
        raise RuntimeError("\n".join(errors))


if __name__ == "__main__":
    if sys.argv[1:] == ["build"]:
        combined(True)
    elif not sys.argv[1:]:
        try:
            combined(False)
        except Exception as e:
            run.evidence["failure"] = str(e)
            raise
        finally:
            Path("evidence.json").write_text(json.dumps(run.evidence,indent=2)+"\n")
    else:
        raise SystemExit("usage: ./check.sh [build|bench]")
