import json, os, platform, subprocess
from pathlib import Path
w=Path(os.environ['TMPDIR'])
def verify(target):
    x=json.loads((w/(target+'.json')).read_text())
    assert x['ok'] and x['lean_certify_ok'] and x['verification_mode']=='lean4'
    n=x['lean_approved_sites']
    return dict(approved=n,residual=x['lean_total_sites']-n)
data=dict(compiler=os.environ['LASER_PIN'],rust=os.environ['EXACT3_PIN'],host=platform.platform(),
    rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
    rung1=dict(command='laser verify --lean --target=TARGET --json and laser build --lean --release',
        native64=verify('native64'),wasm32=verify('wasm32')),
    rung2=dict(command='cargo build --offline --locked -p exact-game-camera, python3 oracle/record.py, cmp, laser test',
        vectors=len((w/'rect.tsv').read_text().splitlines()),tests=(w/'tests.lsrk').read_text().count('pub fn test_cam_'),rig_calls=sum(bool(l) for l in (w/'rigs.tsv').read_text().splitlines()),mutants_refused=int((w/'mutations').read_text())))
import re
def counts(name):
    log=(w/(name+".log")).read_text()
    passed=sum(map(int,re.findall(r"test result: ok. (\d+) passed",log)))
    assert passed and "FAILED" not in log
    return passed
data["rung2"]["wasm_rows"]=int((w/"wasm.rows").read_text().split()[1])
data["rung3"]=dict(command="cargo test --offline --locked --no-fail-fast -p exact-game-PACKAGE",camera=counts("camera"),session=counts("session"))
data["rung2"]["observed_integration_cases"]=sum(map(len,json.loads((w/"traces.json").read_text()).values()))
Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
