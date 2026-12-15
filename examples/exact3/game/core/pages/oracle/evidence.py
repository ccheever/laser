import json
import os
from pathlib import Path
import platform
import re
import sys
import hashlib

group = Path(sys.argv[1])
def pin(name, default):
    path = Path(os.environ.get("KPORT", ".")) / (name+"-pin")
    return path.read_text().strip() if path.exists() else os.environ.get(name.upper()+"_PIN", default)

def lean(target):
    x = json.loads(Path(target+'.json').read_text())
    assert x["ok"] and x["lean_certify_ok"] and x["verification_mode"]=="lean4"
    approved = x["lean_approved_sites"]
    return dict(approved=approved, residual=x["lean_total_sites"]-approved)

a,b = re.search(r'3-arm parity test [^:]+: (\d+)/(\d+) passed',Path("tests.log").read_text()).groups()
assert int(a)==int(b)>0
receipt = dict(host=platform.platform(), compiler=pin("compiler","dc92ac9bdf9c69cb80b57c2959c232341494323a"),
               exact3=pin("exact3","fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"),
               binary=hashlib.sha256(Path(os.environ["LASER"]).read_bytes()).hexdigest(),
               source=hashlib.sha256(Path("pages.lsrk").read_bytes()).hexdigest(),
               rung1=dict(commands=["laser verify pages.lsrk --lean --target=TARGET --json",
                                    "laser build pages.lsrk --release --lean --target=TARGET"],
                          native64=lean("native64"), wasm32=lean("wasm32")),
               rung2=dict(commands=["cargo build --offline --locked -p exact-game-core",
                                    "./record", "laser test tests.lsrk", "python3 oracle/mutate.py"],
                          tests=int(a), declarations=Path("registration.txt").read_text().splitlines(),
                          mutations=Path("mutations.log").read_text().splitlines(), index_steps=672))
def results(name):
    s=Path(name+".log").read_text()
    groups=re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;",s)
    assert groups and 'FAILED' not in s
    return dict(passed=sum(int(p) for p,_ in groups),ignored=sum(int(i) for _,i in groups))

core=Path("exact-game-core.log").read_text()
names=re.findall(r"^test (paged\w*::\S+).* \.\.\. ok$",Path("cases.log").read_text(),re.M)
assert len(names)==54 and all(("test "+name+" ") in core for name in names)
reg=re.findall(r"^test paged::registration_tests::(\w+) \.\.\. ok$",core,re.M)
assert len(reg)==2
receipt['rung2'].update(map_traces=8,wasm=Path('wasm.log').read_text().strip(),
                         oracle_cases=results('cases'),inputs=Path('inputs.txt').read_text().splitlines())
receipt['rung2']['commands']+=['./index','./maps','./cases --test-threads=2','node oracle/wasm.mjs']
fixture=Path('fixture.log').read_text()
assert '9/9 passed' in fixture and fixture.count('refused')==2
assert Path('store.txt').read_bytes()==(group/'oracle/store.txt').read_bytes()
receipt['rung2'].update(store_projection=dict(tests=9,mutations=['length','decimal'],lean=lean('fixture')))
receipt['rung2']['commands']+=['./store','python3 oracle/store.py','laser test fixture_store.lsrk','laser verify fixture_store.lsrk --lean --json']
packages=['exact-game-core','exact-game-physics-kinematic']
receipt['rung3']=dict(commands=['python3 oracle/adapter/overlay.py WORK']+['cargo test --offline --locked -p '+p for p in packages],
                      packages={p:results(p) for p in packages},paged_tests=names+['paged::registration_tests::'+n for n in reg],
                      scope="Index and stream through K. Map policy and registration through K. Generic Data, PagedVec and external callbacks remain Rust.")
(group/"evidence.json").write_text(json.dumps(receipt,indent=2)+"\n")
