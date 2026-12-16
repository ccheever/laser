"""Replay committed outputs on Wasm, then challenge the native differential."""
import json
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys

work = Path(os.environ["TMPDIR"])
laser = os.environ["LASER"]

def published():
    """R13: every vendored file equals its published copy; base files equal
    the newest snapshot. Print the snapshot each one equals."""
    exact3 = Path("../../..")
    snapshots = exact3/"base/snapshot"
    newest = max(p.name for p in snapshots.iterdir() if p.is_dir())
    for path in sorted(Path("vendor").rglob("*.lsrk")):
        if path.parts[1]=="base":
            same=[d.name for d in sorted(snapshots.iterdir()) if (d/path.name).is_file() and (d/path.name).read_bytes()==path.read_bytes()]
            if newest not in same:
                raise ValueError(f"{path} equals snapshots {same}, not the newest {newest}")
            print(path,"matches base",newest,flush=True)
        else:
            ref = exact3/("cli/op" if path.parts[1]=="op" else "diag")/path.name
            if not ref.is_file() or path.read_bytes()!=ref.read_bytes():
                raise ValueError(f"{path} differs from {ref}")
            print(path,"matches",ref,flush=True)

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
        "sdk":('if mode==41: return op_write(edit dst: d, p: 0, s: b"[3,[','if mode==40: return op_write(edit dst: d, p: 0, s: b"[3,['),
        "gone":("if state==AT_GONE.len: return 0","if state>=AT_GONE.len-1: return 0"),
        "cut":("if (raw[q]&192)!=128: return q","if (raw[q]&192)!=128: return q+1"),
        "signal":("No such process","Bad process"),
        "limit":("target>10240: target=10240","target>10240: target=10241"),
        "cleanup":("op=9\n","op=8\n"),
        "artifact":("block[rest]=128","block[rest]=0"),
        "digest_tail":("if rest>=56:","if rest>56:"),
        "digest_count":("as_u64(s.len/64*64)","as_u64(s.len/64)"),
        "publication":("simulator test exited","child exited"),
        "compiler_debug":("CompileError { pass: ","CompileError { id: "),
        "compiler_warning":('s: b" warning"','s: b" notice"'),
        "catalog_title":("An Apple qualification check failed","An Apple qualification check ran"),
        "list_column":("x: rows[i+2]","x: rows[i+1]"),
        "clock_op":("task==4 or task==12: op=25","task==4 or task==12: op=24"),
        "message_span":("if rows[i+3]>as_u64(bytes.len): return OP_BAD","if false: return OP_BAD"),
        "artifact_wrap":("size[0]=total","size[0]=total&0xffff"),
        "artifact_size":("size[0]=total","size[0]=0"),
        "variable_root":("base_compare(a: x, b: y)!=0: return AtDiagnosticsPart","false: return AtDiagnosticsPart"),
        "argv":("ends:, skip: 1, start: p","ends:, skip: 0, start: p"),
        "terminal":("if c!=34: continue","if c==34: continue"),
        "order":("if job[6]!=0: job[12]=2","if job[6]!=0: job[12]=1"),
        "output":("if b[t[i]]==34:","if b[t[i]]!=34:"),
    }
    # Reuse only identical source, tests, compiler, and substitutions.
    identity=hashlib.sha256((source+tests+os.environ["K_PIN"]+json.dumps(seeds)
                             +Path("oracle/verify.py").read_text()).encode()).hexdigest()
    cache=work/("negative-"+identity+".json")
    if cache.exists():
        cached=json.loads(cache.read_text())
        if set(cached)==set(seeds) and all(cached.values()):
            print("Identical negative controls", identity, flush=True)
            return cached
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
    cache.write_text(json.dumps(counts))
    return counts

from mutate import survey
