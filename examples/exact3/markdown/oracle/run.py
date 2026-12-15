"""Build from K alone. Require fresh, successful results from every gate."""
import hashlib
import json
import os
import pathlib
import platform
import re
import shutil
import subprocess
import sys

Path=pathlib.Path
D=Path(os.environ["D"])
laser=os.environ["LASER"]
build_only=sys.argv[1:]==["build"]
def pin(key,filename,tree):
    if key=="COMPILER_PIN":
        for var in ["K_PIN","LASER_PIN"]:
            if os.environ.get(var):
                return subprocess.check_output(["printenv",var],text=True).strip()
    if os.environ.get("KPORT"):
        path=Path(os.environ["KPORT"])/filename
        if path.is_file():
            return subprocess.check_output(["cat",path],text=True).strip()
    if os.environ.get(key):
        return subprocess.check_output(["printenv",key],text=True).strip()
    return subprocess.check_output(["git","-C",tree,"rev-parse","HEAD"],text=True).strip()

binary=Path(shutil.which(laser)).resolve()
result=dict(host=platform.platform(),rungs={"1":[],"2":[],"3":[]},complete=False,
            compiler_sha256=hashlib.sha256(binary.read_bytes()).hexdigest())
if not build_only:
    result.update(compiler=pin("COMPILER_PIN","compiler-pin",binary.parent),
                  exact3=pin("EXACT3_PIN","exact3-pin",os.environ["R"]),
                  rustc=subprocess.check_output(["rustc","--version"],text=True).strip())
    if not result["rustc"].startswith("rustc 1.100.1 "):
        raise SystemExit("select Rust 1.100.1 for the reference")
    for key in ("compiler","exact3"):
        if not re.fullmatch(r"[0-9a-f]{40}",result[key]):raise ValueError(key)
def save():
    if result['complete'] and hashlib.sha256(binary.read_bytes()).hexdigest()!=result['compiler_sha256']:
        raise SystemExit("Laser changed during this run. Repeat with a stable compiler.")
    target=D/"build.json" if build_only else D/"evidence.json"
    target.write_text(json.dumps(result,indent=2)+'\n')

def display(s):
    return s.replace(str(D),'$D').replace(laser,'$LASER')

def run(rung,*args,expect=()):
    cmd=list(map(str,args))
    print(display(' '.join(cmd)),flush=True)
    entries=result['rungs'][str(rung)]
    log=D/f'run-{rung}-{len(entries)}.log'
    with log.open('w') as f:
        p=subprocess.run(cmd,stdout=f,stderr=subprocess.STDOUT)
    txt=log.read_text()
    counts=[display(x)[:1200] for x in txt.splitlines()
            if re.search(r'^(test result:|3-arm|matched|replayed|refused|verify |[0-9]+ vectors|error)|CheckIr sites approved|LEAN [0-9]+',x)]
    missing=[pattern for pattern in expect if not re.search(pattern,txt,re.M)]
    entry=dict(command=display(' '.join(cmd)),exit=p.returncode,counts=counts)
    entries.append(entry)
    if p.returncode or missing:
        entry.update(output=display(txt[-1400:]),missing=missing)
    save()
    print('\n'.join(counts[:10]),flush=True)
    if p.returncode or missing:raise SystemExit(f"missing {missing}, exit {p.returncode}\n{txt[-1400:]}")
    return txt

save()
from source import joined
src=joined()
md=D/'md.lsrk'
md.write_text(src)
result['source_sha256']=hashlib.sha256(md.read_bytes()).hexdigest()
run(1,laser,'verify',md,'--lean',expect=['CHECKED'])
run(1,laser,'build',md,'--target=native64','--release','--lean','--emit-abi',D/'k',expect=['CheckIr sites approved by Lean'])
if build_only:
    result['complete']=True
    save()
    sys.exit(0)
run(2,'bash','oracle/ref.sh',expect=['ok. 20 passed','ok. 68 passed','ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered'])
run(2,'bash','oracle/capture.sh',expect=['ok. 93 passed; 0 failed'])
run(2,'rustc','--edition','2021','-O','oracle/unicode.rs','-o',D/'unicode')
if subprocess.check_output([D/'unicode'])!=Path('unicode.lsrk').read_bytes():
    raise SystemExit("Unicode alphanumeric boundaries differ from pinned Rust")
result['unicode_check']="matched all Rust scalar boundaries"
run(2,'bash','oracle/refusals.sh',expect=['ok. 2 passed; 0 failed'])
run(2,'python3','oracle/vectors.py',expect=['^[0-9]+ vectors'])
words,count,pilot=(D/'sizes').read_text().split()
result['vectors']=json.loads((D/'manifest.json').read_text())
if int(count)<84872 or count!=pilot:raise SystemExit("incomplete capture")
boundary=D/'boundary.lsrk'
boundary.write_text(src+'\n'+Path('reader_test.lsrk').read_text())
run(2,laser,'test',boundary,expect=['4/4 passed'])
run(2,'clang','-O3','-ffp-contract=off','-shared','-fPIC',D/'k/md.c','-o',D/'libmd.so')
run(2,'python3','oracle/check.py',expect=[f'^matched {count} .*failed 0'])
run(2,'python3','oracle/reach.py',expect=['^matched .* function entries'])
result['entries']=json.loads((D/'reach.json').read_text())
run(2,laser,'build',md,'--target=wasm32','--release','--lean','-o',D/'md.wasm',expect=['wasm32'])
run(2,'node','oracle/wasm.js',D/'md.wasm',D/'vectors.bin',words,count,expect=[f'replayed {count} vectors'])
run(2,laser,'build',md,'--target=native64','--release','--lean','--force-all-checks','--emit-abi',D/'checked',expect=['CheckIr sites approved by Lean'])
run(2,'clang','-O1','-ffp-contract=off','-fsanitize=address,undefined','-fno-sanitize-recover=all','-I',D/'checked',D/'checked/md.c','oracle/replay.c','-o',D/'checked-test')
run(2,D/'checked-test',D/'vectors.bin',words,count,expect=[f'replayed {count} vectors'])
run(2,'python3','oracle/generate.py',expect=['^198656 vectors from 65536 generated documents','^replayed 198656 vectors on Wasm32'])
run(2,'python3','oracle/pilot.py',expect=['^3-arm '])
result['pilot_results']=json.loads((D/'pilot-results.json').read_text())
run(2,'python3','oracle/audit.py',expect=['matched 93'])
run(2,'python3','oracle/mutations.py',expect=['^refused '])
run(2,'python3','oracle/corpus.py',expect=['^matched .* committed vectors'])
run(2,'python3','oracle/fault.py',expect=['^replayed .* vectors','^matched private guards'])
run(2,'python3','oracle/recheck.py',expect=['^refused '])
run(3,'bash','oracle/adapter/run.sh',expect=['ok. 20 passed','ok. 69 passed','ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered','ok. 3 passed','^matched exact-markdown runtime request','^matched llp-terminal runtime request','test apply_order .*ok','test admission::abi_boundaries .*ok','matched large 8506923','matched large 9000000'])
result['complete']=True
save()
print("All Markdown gates passed.")
