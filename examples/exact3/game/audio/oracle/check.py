import os, subprocess, json, platform, re, hashlib
from pathlib import Path
s=Path(os.environ['S'])
lean=json.loads((s/'lean.json').read_text())
suite=(s/'suite.lsrk').read_text()
mutants=[
    ('retention','if n<cap: n+=1','if n<cap: n+=0'),
    ('wrap','(back+i+1)','(back+i+0)'),
    ('clear','ring[2]=0\n\treturn 0','ring[2]=1\n\treturn 0'),
    ('stereo','src[i*2+1]','src[i*2]'),
]
for name,before,after in mutants:
    assert before in suite
    path=s/(name+'.lsrk')
    path.write_text(suite.replace(before,after,1))
    r=subprocess.run([os.environ['LASER'],'test',path],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (s/(name+'.log')).write_text(r.stdout)
    print(name,r.returncode,r.stdout[-140:])
    assert r.returncode and 'FAIL' in r.stdout.upper()
integrated=(s/"integrated.log").read_text()
passed=sum(map(int,re.findall(r"test result: ok. (\d+) passed",integrated)))
report=dict(compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],host=platform.platform(),
    source_sha256=hashlib.sha256((s/'audio.lsrk').read_bytes()).hexdigest(),command='./check.sh',
    rungs={'1':dict(commands=['laser verify audio.lsrk --lean --json','laser build audio.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libaudio.a','laser build suite.lsrk --lean --release --target=wasm32 -o suite.wasm','node oracle/wasm.mjs'],
        approved=lean['lean_approved_sites'],residual=lean['lean_total_sites']-lean['lean_approved_sites'],ok=lean['lean_certify_ok']),
        '2':dict(commands=['cargo build --release --offline --locked -p exact-game-audio','oracle > vectors.lsrk','laser test suite.lsrk','python3 oracle/check.py'],
            vectors_sha256=hashlib.sha256((s/'vectors.lsrk').read_bytes()).hexdigest(),
            wasm=(s/'wasm.log').read_text().strip(),tests=(s/'test.log').read_text().strip(),mutations=[m[0] for m in mutants]),
        '3':dict(commands=['bash oracle/adapter/run.sh','cargo test --offline --locked --no-fail-fast -p exact-game-audio -p exact-game-music'],passed=passed,complete=False)})
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
