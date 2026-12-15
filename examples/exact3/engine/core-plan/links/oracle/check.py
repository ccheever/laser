"""Rebuild in scratch. Comparisons always use the committed answers."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

root = Path.cwd()
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(prefix="cp_links_", dir=target))
os.environ["TMPDIR"] = str(work)
laser = Path(os.environ["LASER"]).resolve()
rust = Path(os.environ.get("RUST_TREE", ".")).resolve()
cargo = ["--offline", "--locked", "--config", 'profile.dev.package."*".opt-level=0']
rungs = {str(i): [] for i in range(1, 4)}
evidence = dict(host=platform.platform(), rungs=rungs)
types = Path(os.environ.get("CP_TYPES","../types.lsrk")).resolve()


def run(n, *args, cwd=work, refusal=False, **meta):
    cmd = list(map(str, args))
    result = subprocess.run(cmd, cwd=cwd, text=True, capture_output=True)
    label = shlex.join(cmd)
    for path, name in [(laser,"LASER"),(work,"BUILD"),(target,"CARGO_TARGET_DIR"),(root,"GROUP"),(rust,"RUST_TREE")]:
        label = label.replace(str(path), "$"+name)
    entry = dict(command=label, exit=result.returncode, **meta)
    if n:
        rungs[str(n)].append(entry)
    log = result.stdout + result.stderr
    lean = re.search(r'(\d+)/(\d+) sites Lean-certified|LEAN (\d+)/(\d+)',log)
    if lean:
        a,b = [int(x) for x in lean.groups() if x]
        entry.update(approved=a,residual=b-a)
    summary = re.search(r'(\d+)/(\d+) passed',log)
    if summary:
        entry.update(passed=int(summary[1]), tests=int(summary[2]))
    if refusal:
        if result.returncode and summary and int(summary[1])<int(summary[2]):
            entry["refused"] = True
            return
        raise RuntimeError(label+" mutation escaped or failed to compile\n"+log[-800:])
    if result.returncode:
        raise RuntimeError(label+"\n"+log[-2400:])
    if lean or summary:
        print(entry,flush=True)
    return result.stdout


def public():
    build = run(2,"cargo","build",*cargo,"-p","exact-core-plan","--message-format=json",cwd=rust)
    libs = [Path(f) for line in build.splitlines() for f in json.loads(line).get("filenames",[])
            if f.endswith((".rlib",".so",".dylib"))]
    core, = [p for p in libs if p.name.startswith("libexact_core_plan")]
    run(2,"rustc","--edition=2024","--extern",f"exact_core_plan={core}",
        *sorted({f"-Ldependency={p.parent}" for p in libs}),root/"oracle/public.rs","-o","public")
    return run(2,"./public")


def blob(data):
    return 'b"'+''.join(f'\\x{n:02x}' for n in data)+'"'


def replay(data):
    lines=[]
    for row in data.splitlines():
        kind,*fields=row.split("\t")
        if kind=="source":
            i,ops,page,sched=fields
            lines.append(f'cp_links_sources(preset: {i}, operations: {blob(map(int,ops))}, edit dst: buf.as_mut_slice())==0 and buf[3]=={page} and buf[10]=={sched}')
        else:
            raise ValueError(row)
    body=''
    for i in range(0,len(lines),12):
        body+=f'\npub fn test_cp_links_{i}() -> bool:\n\tvar buf: FixedArray[u32, 11]=fixed_new()\n'
        body+=''.join(f'\tif not ({s}): return false\n' for s in lines[i:i+12])
        body+='\treturn true\n'
    return body


def main():
    shutil.copy(types,work/"types.lsrk")
    shutil.copy("links.lsrk",work)
    source=types.read_text()+Path("links.lsrk").read_text().split("\n",1)[1]
    suite=replay(Path("oracle/vectors.tsv").read_text())
    (work/"suite.lsrk").write_text(source+suite)
    if sys.argv[1:]==["replay"]:
        run(2,laser,"test","suite.lsrk")
        return
    evidence.update(compiler=run(0,"git","-C",laser.parent,"rev-parse","HEAD").strip(),
                    compiler_sha256=hashlib.sha256(laser.read_bytes()).hexdigest(),
                    rustc=run(0,"rustc","--version").strip(),exact3=os.environ["EXACT3_PIN"])
    run(1,laser,"build","links.lsrk","--release","--lean","--emit-abi","abi","--static-lib","abi/liblinks.a")
    data=public()
    assert data==Path("oracle/vectors.tsv").read_text()
    run(1,laser,"verify","suite.lsrk","--lean")
    run(2,laser,"test","suite.lsrk",vectors=len(data.splitlines()))
    for old,new in [("preset>=3","preset>3"),("v.page=1","v.page=0")]:
        assert source.count(old)==1
        (work/"fault.lsrk").write_text(source.replace(old,new)+suite)
        run(2,laser,"test","fault.lsrk",refusal=True,seed=old)
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")


if __name__=="__main__":
    main()
