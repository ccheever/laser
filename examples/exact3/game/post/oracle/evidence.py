import json, os, pathlib, platform, subprocess, collections
w=pathlib.Path(os.environ['W'])
def load(name):
    return json.loads((w/name).read_text())
def version(*args):
    return subprocess.check_output(args,text=True).strip()
lean,tests,bad=map(load,['lean','test','bad'])
assert lean['ok'] and lean['lean_certify_ok']
assert tests['ok'] and tests['passed'] and all(e['status']=='complete' for e in tests['entries'])
assert bad['failed']>0
evidence=dict(host=platform.platform(), rust=version("rustc","--version"),
              exact3=os.environ['EXACT3_PIN'],laser=version(os.environ['LASER'],"--version"),
              rung1=dict(commands=['laser verify post.lsrk --lean --json','laser build post.lsrk --lean --release --emit-abi abi --static-lib libgp.a','laser build post.lsrk --lean --release --target=wasm32 -o post.wasm'],
                         functions=lean['verified_fns'],approved=lean['lean_approved_sites'],
                         residual=lean['lean_total_sites']-lean['lean_approved_sites']),
              rung2=dict(commands=['cargo build -p exact-game-post --lib --offline --locked --release','laser test test.lsrk --json','laser test bad.lsrk --json'],
                         cases=collections.Counter(line.split()[0] for line in open('oracle/vectors')),
                         tests=tests['passed'],mutant_failures=bad['failed']))
pathlib.Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
