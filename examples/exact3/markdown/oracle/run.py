"""Build from K alone. Require fresh, successful results from every gate."""
from collections import Counter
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
snapshot=subprocess.check_output(['python3','../base/refresh.py','vendor/base'],text=True)
version=max(p.name for p in Path('../base/snapshot').glob('[0-9][0-9][0-9]') if p.is_dir())
if not re.fullmatch(r'\d{3}',version) or f'files match {version}, copied 0' not in snapshot:
    raise SystemExit('vendored bytes differ from the newest published snapshot')
result['vendor']=[line.replace(str(Path.cwd())+'/', '') for line in snapshot.splitlines()]
print(*result['vendor'],sep='\n',flush=True)
save()
from source import joined
src=joined()
md=D/'md.lsrk'
md.write_text(src)
result['source_sha256']=hashlib.sha256(md.read_bytes()).hexdigest()
run(1,laser,'verify',md,'--lean',expect=['CHECKED'])
run(1,laser,'build',md,'--target=native64','--release','--lean','--emit-abi',D/'k',expect=['CheckIr sites approved by Lean'])
from widen import generate,joined_wide,variants
generate()
result['wide']={}
for name,banks in variants.items():
    wide=D/f'{name}.lsrk'
    wide.write_text(joined_wide(name))
    result['wide'][name]=dict(banks=banks,source_sha256=hashlib.sha256(wide.read_bytes()).hexdigest())
    run(1,laser,'build',wide,'--target=native64','--release','--lean','--emit-abi',D/'k',
        '--static-lib',D/'k'/f'lib{name}.a',expect=['CheckIr sites approved by Lean'])
import pages
pages.generate()
pg=D/'pg.lsrk'
pg.write_text(pages.joined())
result['pages']=dict(source_sha256=hashlib.sha256(pg.read_bytes()).hexdigest())
run(1,laser,'build',pg,'--target=native64','--release','--lean','--emit-abi',D/'k',
    '--static-lib',D/'k/libpg.a',expect=['CheckIr sites approved by Lean'])
if build_only:
    result['complete']=True
    save()
    sys.exit(0)
stock=run(2,'bash','oracle/ref.sh',expect=[r'^test result: ok\. [1-9]'])
run(2,'bash','oracle/capture.sh',expect=[r'^test result: ok\. [1-9]'])
run(2,'rustc','--edition','2021','-O','oracle/unicode.rs','-o',D/'unicode')
if subprocess.check_output([D/'unicode'])!=Path('unicode.lsrk').read_bytes():
    raise SystemExit("Unicode alphanumeric boundaries differ from pinned Rust")
result['unicode_check']="matched all Rust scalar boundaries"
run(2,'bash','oracle/refusals.sh',expect=['test apply_order .*ok','test preserve_edited_records .*ok'])
run(2,'python3','oracle/vectors.py',expect=['^[0-9]+ vectors'])
words,count,pilot=(D/'sizes').read_text().split()
result['vectors']=json.loads((D/'manifest.json').read_text())
if int(count)<=0 or count!=pilot:raise SystemExit("incomplete capture")
boundary=D/'boundary.lsrk'
boundary.write_text(src+'\n'+Path('reader_test.lsrk').read_text())
boundary_tests=Path('reader_test.lsrk').read_text().count('pub fn test_md_')
if not boundary_tests:raise ValueError('no boundary tests')
run(2,'python3','oracle/parity.py',boundary,expect=[f'{boundary_tests}/{boundary_tests} passed'])
run(2,'clang','-O3','-ffp-contract=off','-shared','-fPIC',D/'k/md.c','-o',D/'libmd.so')
run(2,'python3','oracle/check.py',expect=[f'^matched {count} .*failed 0'])
run(2,'python3','oracle/reach.py',expect=['^matched .* function entries'])
result['entries']=json.loads((D/'reach.json').read_text())
run(2,laser,'build',md,'--target=wasm32','--release','--lean','-o',D/'md.wasm',expect=['wasm32'])
wasm=(D/'md.wasm').read_bytes()
result['wasm']=dict(bytes=len(wasm),sha256=hashlib.sha256(wasm).hexdigest(),
                    tools={t:subprocess.check_output([t,'--version'],text=True).splitlines()[0]
                           for t in ['clang','wasm-ld'] if shutil.which(t)})
run(2,'node','oracle/wasm.js',D/'md.wasm',D/'vectors.bin',words,count,expect=[f'replayed {count} vectors'])
run(2,laser,'build',md,'--target=native64','--release','--lean','--force-all-checks','--emit-abi',D/'checked',expect=['CheckIr sites approved by Lean'])
run(2,'clang','-O1','-ffp-contract=off','-fsanitize=address,undefined','-fno-sanitize-recover=all','-I',D/'checked',D/'checked/md.c','oracle/replay.c','-o',D/'checked-test')
run(2,D/'checked-test',D/'vectors.bin',words,count,expect=[f'replayed {count} vectors'])
run(2,'python3','oracle/generate.py',expect=['^198656 vectors from 65536 generated documents','^replayed 198656 vectors on Wasm32'])
run(2,'python3','oracle/pilot.py',expect=['^3-arm '])
result['pilot_results']=json.loads((D/'pilot-results.json').read_text())
run(2,'python3','oracle/audit.py',expect=[r'^matched [1-9][0-9]* test names'])
run(2,'python3','-c',"import sys;sys.path.insert(0,'oracle');from edges import check_edges;check_edges()",
    expect=['^matched .* additional Rust boundaries','^replayed .* vectors on Wasm32'])
run(2,'python3','oracle/corpus.py',expect=['^matched .* committed vectors'])
run(2,'python3','oracle/wide_check.py',expect=[
    f'^matched [1-9][0-9]* committed vectors on {banks} banks, retry and all bank crossings'
    for banks in variants.values()])
run(2,'python3','oracle/fault.py',expect=['^replayed .* vectors','^matched private guards'])
tests=D/'page-tests.lsrk'
tests.write_text(pg.read_text()+'\n'+Path('oracle/pages_test.lsrk').read_text())
run(2,'python3','oracle/parity.py',tests,expect=['^3-arm '])
run(2,laser,'build',tests,'--target=wasm32','--release','--lean','-o',D/'page-tests.wasm',expect=['wasm32'])
run(2,'node','oracle/pages_wasm.js',D/'page-tests.wasm',expect=['^matched paged tests on Wasm32'])
run(2,'clang','-shared','-fPIC','-O3','-ffp-contract=off',D/'k/pg.c','-o',D/'k/libpg.so')
run(2,'python3','oracle/page_check.py',expect=['^matched 72540 staged calls with [1-9][0-9]* page changes'])
run(2,'python3','oracle/sweeps.py',result['compiler'],expect=['^matched .* sweep'])
result['sweeps_sha256']=hashlib.sha256(Path('oracle/sweeps.json').read_bytes()).hexdigest()
adapter=run(3,'bash','oracle/adapter/run.sh',expect=[
    '^matched exact-markdown runtime request','^matched llp-terminal runtime request',
    '^test llp_reader_.*ok','test apply_order .*ok','test preserve_edited_records .*ok',
    'test admission::abi_boundaries .*ok','test small_loan .*ok','test large_structured .*ok','test large_plain .*ok','test large_json .*ok',
    'test audit_paragraph .*ok','test window_boundaries .*ok','test bounded_stream .*ok',
    *[f'^test {name} .*ok' for name in re.findall(r'^fn (\w+)\(\) \{',Path('oracle/ceiling.rs').read_text(),re.M)],
    *[f'^matched six operations on {n} bytes' for n in (1000000,16000000,80000000,256000000)],
    'test wide_limits .*ok','^matched validation and both case mappings on','matched large 8506923','matched large 9000000','^matched emphasis 99996',
    *[f'^matched prefix overflow checks={c} debug={d}' for c in ['true','false'] for d in ['true','false']],
    '^matched 27 staged adapter results','^matched 1000000 generated paged styles',r'^refused [1-9]\d* adapter bypasses',
    r'^matched [1-9]\d* public functions','^refused stock wire::json_string',r'^refused ([1-9]\d*) of \1 stock answers',
    '^refused partial bypass plain','^refused partial bypass reply_runs','^matched 1000000 generated inputs per typed entry'])
# Unit module paths and doctest line numbers change when bodies move.
def cases(log,states):
    names=re.findall(r'^test (.+?) \.\.\. (?:'+states+r')',log,re.M)
    return Counter(n.split(' (line ')[0].split('::')[-1] for n in names)
expected=cases(stock,'ok|ignored')
observed=cases(adapter.split('matched exact-markdown runtime request')[0],'ok')
if not expected or expected!=observed:
    raise SystemExit(f"adapter test list differs: missing {expected-observed}, extra {observed-expected}")
result['adapter_tests']=sum(observed.values())
result['complete']=True
save()
print("All Markdown gates passed.")
