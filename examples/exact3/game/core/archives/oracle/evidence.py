import json, os, platform, re, subprocess, hashlib
from pathlib import Path
here = Path(os.environ['AR_DIR'])
def pin(name, key):
    p = Path(os.environ.get("KPORT",".")) / name
    return p.read_text().strip() if p.exists() else os.environ[key]
def lean(t):
    j=json.loads(Path(t+'.json').read_text())
    assert j['lean_certify_ok'] and j['verification_mode']=='lean4'
    n=j['lean_approved_sites']
    return dict(approved=n,residual=j['lean_total_sites']-n)
tests = re.findall(r'(\d+)/(\d+) passed',Path('replay.log').read_text())
assert tests and all(a==b for a,b in tests)
records=sum(int(l.split("\t")[1]) for l in Path("vectors.tsv").read_text().splitlines())
report=dict(host=platform.platform(),exact3=pin('exact3-pin','EXACT3_PIN'),
    compiler=os.environ['K_PIN'],
    laser_sha256=hashlib.sha256(Path(os.environ['LASER']).read_bytes()).hexdigest(),
    rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
    rung1=dict(command='laser verify archive.lsrk --lean --target=T --json and laser build --lean --release', native64=lean('native64'),wasm32=lean('wasm32')),
    differential=dict(command='cargo build --offline --locked + rustc oracle/prefix.rs + laser test replay.lsrk',passed=sum(int(a) for a,b in tests),
        recorded=records, wasm=int(Path("wasm.log").read_text().split()[0]), mutations=len(Path("mutations.log").read_text().splitlines()),prefixes=Path('prefix.lsrk').read_text().count('if gc_archives_prefix')))
(here/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
