import csv
import json
import os
from pathlib import Path
import platform
import re
import sys
import hashlib

group = Path(sys.argv[1])
def pin(name):
    path = Path(os.environ.get("KPORT", ".")) / (name+"-pin")
    if path.exists():
        return path.read_text().strip()
    if name == "compiler":
        return os.environ.get("K_PIN") or os.environ.get("LASER_PIN") or os.environ["COMPILER_PIN"]
    return os.environ["EXACT3_PIN"]

def lean(target):
    x = json.loads(Path(target+'.json').read_text())
    assert x["ok"] and x["lean_certify_ok"] and x["verification_mode"]=="lean4"
    approved = x["lean_approved_sites"]
    return dict(approved=approved, residual=x["lean_total_sites"]-approved)

a,b = re.search(r'3-arm parity test [^:]+: (\d+)/(\d+) passed',Path("tests.log").read_text()).groups()
assert int(a)==int(b)==len(re.findall(r"^pub fn test_gc_pages_",Path("tests.lsrk").read_text(),re.M))>=51
compiler=Path("compiler.log").read_text().strip()
assert compiler==pin("compiler") and re.fullmatch("[a-f0-9]{40}",compiler)
rustc=Path("rustc.log").read_text().strip()
assert rustc.startswith("rustc 1.100.1 ")
receipt = dict(host=platform.platform(), compiler=compiler, rustc=rustc,
               exact3=pin("exact3"), audit=Path("audit.log").read_text().splitlines(),
               binary=hashlib.sha256(Path(os.environ["LASER"]).read_bytes()).hexdigest(),
               source=hashlib.sha256(Path("pages.lsrk").read_bytes()).hexdigest(),
               rung1=dict(commands=["laser verify pages.lsrk --lean --target=TARGET --json",
                                    "laser build pages.lsrk --release --lean --target=TARGET"],
                          native64=lean("native64"), wasm32=lean("wasm32")),
               rung2=dict(commands=["cargo build --offline --locked -p exact-game-core",
                                    "./record", "laser test tests.lsrk", "python3 oracle/mutate.py"],
                          tests=int(a), test_sha256=hashlib.sha256(Path("tests.lsrk").read_bytes()).hexdigest(),
                          declarations=Path("registration.txt").read_text().splitlines(),
                          mutations=Path("mutations.log").read_text().splitlines(), index_steps=672))
def results(name):
    s=Path(name+".log").read_text()
    groups=re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;",s)
    assert groups, name
    totals = dict(zip(("passed","failed","ignored"), (sum(map(int, col)) for col in zip(*groups))))
    if totals["failed"]:
        totals["failures"] = re.findall(r"^test (\S+) .*FAILED$",s,re.M)
        totals["assertions"] = re.findall(r"panicked at ([^\n]+\nassertion [^\n]+\n +left: [^\n]+\n +right: [^\n]+)",s)
        totals["errors"] = re.findall(r"^error: .+$",s,re.M)
    return totals

core=Path("debug-exact-game-core.log").read_text()
names=re.findall(r"^test (paged\w*::\S+).* \.\.\. ok$",Path("cases.log").read_text(),re.M)
linked=re.findall(r"^test (paged\w*::\S+).* \.\.\. ok$",core,re.M)
assert len(names)==54 and set(names)<=set(linked)
reg=re.findall(r"^test paged::registration_tests::(\w+) \.\.\. ok$",core,re.M)
assert len(reg)==2
trace=Path('order.bin').read_bytes()
assert trace.count(255)==101 and len(trace)==101+2*685
assert len(set(receipt['rung2']['mutations']))==46
assert all(m.startswith('refused ') for m in receipt['rung2']['mutations'])
receipt['rung2'].update(comparisons=(len(trace)-101)//2,map_traces=8,wasm=Path('wasm.log').read_text().strip(),
                         oracle_cases=results('cases'),inputs=Path('inputs.txt').read_text().splitlines())
receipt['rung2']['commands']+=['./index','./order','./maps','./cases --test-threads=2','node oracle/wasm.mjs','node oracle/block_wasm.mjs']
fixture=Path('fixture.log').read_text()
assert '10/10 passed' in fixture and fixture.count('refused')==2
assert Path('store.txt').read_bytes()==(group/'oracle/store.txt').read_bytes()
receipt['rung2'].update(store_projection=dict(tests=10,mutations=['length','decimal'],lean=lean('fixture')))
receipt['rung2']['commands']+=['./store','python3 oracle/store.py','laser test fixture_store.lsrk','laser verify fixture_store.lsrk --lean --json']
receipt['rung2']['commands']+=['./numeric','./block_test']
receipt['rung2']['typed_rows']=Path('blocks.log').read_text().strip()
assert receipt['rung2']['typed_rows']=='36876 typed row edits matched across both page widths'
receipt['rung2']['native_numeric']=Path('numeric.log').read_text().strip()
assert receipt['rung2']['native_numeric']=='34815 numeric operations and signed boundary round trip matched'
assert receipt['rung2']['wasm']=='672 wasm32 edits matched'
receipt['rung2']['wasm_rows']=Path('block-wasm.log').read_text().strip()
assert receipt['rung2']['wasm_rows']=='18438 wasm32 row edits matched'
packages=['exact-game-core','exact-game-physics-kinematic']
commands=['rustc --edition 2021 -Lnative=WORK -lstatic=pages oracle/adapter/constants.rs -o WORK/constants',
          './constants > page_constants.rs','python3 oracle/adapter/overlay.py WORK']
profiles={}
for profile in ['debug','release']:
    profiles[profile]={}
    for package in packages:
        commands.append('cargo test --offline --locked -p '+package+' --no-fail-fast'+(' --release' if profile=='release' else ''))
        profiles[profile][package]=results(profile+'-'+package)
receipt['rung3']=dict(commands=commands,profiles=profiles,
                      full_check_passed=not Path('integration.failed').exists(),
                      paged_tests=sorted(linked),
                      scope="K owns the directory and retained row trees, edit and stream decisions, shape, validation and comparison. Rust lends opaque cells, performs user effects and renders unsupported shapes.")
assert len(set(linked))==56
release=Path('release-exact-game-core.log').read_text()
optimized=re.findall(r"^test (paged\w*::\S+).* \.\.\. ok$",release,re.M)
assert len(set(optimized))==24 and set(optimized)<=set(linked)
receipt['rung3']['release_paged_tests']=sorted(optimized)
with (group / 'coverage.csv').open() as stream:
    ledger=list(csv.DictReader(stream))
assert len(ledger)==len({r['rust_path'] for r in ledger})==13
assert sum(int(r['rust_lines']) for r in ledger)==3101
for row in ledger:
    for source in row['k_paths'].split():
        assert (group/source).is_file()
receipt['rung3']['constants']=Path('page_constants.rs').read_text().splitlines()
receipt['coverage']={}
for rung in [0,1,2,3]:
    rows=[row for row in ledger if int(row['rung'])==rung]
    receipt['coverage'][str(rung)]={'files':len(rows),'lines':sum(int(row['rust_lines']) for row in rows)}
receipt['rung3']['adapter_sha256']={p.name:hashlib.sha256(p.read_bytes()).hexdigest()
                                 for p in sorted((group/'oracle/adapter').iterdir()) if p.is_file()}
(group/"evidence.json").write_text(json.dumps(receipt,indent=2)+"\n")
