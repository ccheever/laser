"""Replay committed outputs on Wasm, then challenge the native differential."""
import csv
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys

work = Path(os.environ["TMPDIR"])
laser = os.environ["LASER"]

def published():
    root = Path(os.environ.get("AT_BASE_SNAPSHOTS", "../../../base/snapshot"))
    if not root.is_dir() and "LANE_ROOT" in os.environ and "AT_BASE_SNAPSHOTS" not in os.environ:
        root=Path(os.environ["LANE_ROOT"])/"laser/examples/exact3/base/snapshot"
    for path in sorted(Path("vendor/base").glob("*.lsrk")):
        ref = root/"006"/path.name
        if not ref.is_file() or path.read_bytes()!=ref.read_bytes():
            raise ValueError(f"{path} differs from base 006")
        print(path,"matches base 006",flush=True)

def wasm(source, tests, count, run, native):
    program = source+"\n"+tests.replace("pub fn test_at_", "@export_abi\npub fn test_at_")
    (work/"portable.lsrk").write_text(program)
    command=["build","portable.lsrk","--release","--lean","--target=wasm32","-o","portable.wasm"]
    log=run([laser,*command],env=native)
    print(log[:250],flush=True)
    ok,total=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    log=run(["node",str(Path("oracle/wasm.js").resolve()),"portable.wasm",str(count)])
    assert f"{count} Wasm replays" in log
    return dict(command="laser "+" ".join(command),approved=ok,residual=total-ok,
                replay=f"node oracle/wasm.js portable.wasm {count}",passed=count)

def negative(source,tests,native):
    # String and operation substitutions supplement kmutate's scalar sites.
    seeds = {
        "classification":("if tag==1: return 3","if tag==1: return 2"),
        "finding":("This check does not qualify.","This check qualifies."),
        "repair":("Install what the message names","Install one tool"),
        "admission":("if tag==3: p=op_write","if tag==2: p=op_write"),
        "compile":("app compilation refused: ","refused: "),
        "receipt":("elapsed_ms","elapsed_SECONDS"),
        "case":("no error recorded","no message"),
        "suite":("--nocapture","--capture"),
        "unknown":("unknown Apple build option","bad option"),
        "app":("if x.hi-x.lo>=9","if x.hi-x.lo>9"),
        "flags":("flags=flags|bit","flags=bit"),
        "child":("build_preparing","build_now"),
        "sdk":("sdk: mode==41","sdk: mode==40"),
        "signal":("No such process","Bad process"),
        "limit":("target>10240: target=10240","target>10240: target=10241"),
        "cleanup":("op=9\n","op=8\n"),
        "artifact":("dg_revision(bytes: data","dg_revision(bytes: path"),
        "publication":("simulator test exited","child exited"),
        "compiler_debug":("CompileError { pass: ","CompileError { id: "),
        "compiler_warning":('s: b" warning"','s: b" notice"'),
        "catalog_title":("An Apple qualification check failed","An Apple qualification check ran"),
        "list_column":("x: rows[i+2]","x: rows[i+1]"),
        "clock_op":("task==4 or task==12: op=25","task==4 or task==12: op=24"),
        "artifact_size":("size[0]=as_u64(data.len)","size[0]=0"),
        "variable_root":("path.eq_at(0,root)","true"),
        "argv":("ends:, skip: 1, start: p","ends:, skip: 0, start: p"),
        "terminal":("if c!=34: continue","if c==34: continue"),
        "order":("if job[6]!=0: job[12]=2","if job[6]!=0: job[12]=1"),
        "output":("if b[t[i]]==34:","if b[t[i]]!=34:"),
    }
    counts={}
    for name,(old,new) in seeds.items():
        # Limit each mutation to a group-owned declaration.
        start=source.index("// AtFailure uses declaration order")
        body=source[:start]+source[start:].replace(old,new,1)
        assert source!=body,name
        (work/"bad.lsrk").write_text(body+"\n"+tests)
        r=subprocess.run([laser,"test","bad.lsrk"],cwd=work,capture_output=True,text=True,env=native)
        log=r.stdout+r.stderr
        (work/f"bad-{name}.log").write_text(log)
        counts[name]=log.count("FAIL test_at_")
        if not r.returncode or not counts[name]:
            raise RuntimeError(f"no assertion refused {name}: {log[-650:]}")
        print(name,counts[name],"failed assertions",flush=True)
    return counts

def survey():
    from join import joined
    import json
    identity=hashlib.sha256()
    for part in [joined(),(work/"assertions.txt").read_text(),os.environ["K_PIN"],
                 Path("oracle/mutate.py").read_text(),Path("order").read_text()]:
        identity.update(part.encode())
    filename=work/("survey-"+identity.hexdigest()+".json")
    if filename.is_file():
        result=json.loads(filename.read_text())
        files={f for f in Path("order").read_text().splitlines() if not f.startswith("vendor/") and f!="unicode.lsrk"}
        if all(n==12 for n in result.values()) and set(result)==files:
            print("Identical survey input",identity.hexdigest(),flush=True)
            return result
    subprocess.run([sys.executable,"-B","oracle/mutate.py"],check=True)
    result={}
    for file in Path("order").read_text().splitlines():
        if file.startswith("vendor/") or file=="unicode.lsrk": continue
        with (work/(file+".tsv")).open() as f:
            rows=list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))
        bad=[row for row in rows if row["result"]!="refused"]
        if bad or not rows:
            raise RuntimeError(f"{file} unresolved mutations: {bad}")
        result[file]=len(rows)
    filename.write_text(json.dumps(result))
    return result
