import json, sys, os, platform, subprocess, re
from pathlib import Path
d=Path(sys.argv[1])
passed, bad = [json.loads(Path(p+'.json').read_text()) for p in ('test','bad')]
assert passed['ok'] and len(passed['entries'])==1 and passed['entries'][0]['status']=='complete'
assert passed['entries'][0]['path']=='replay.lsrk'
assert not bad['ok'] and bad['failed']>0
approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',Path('verify.log').read_text()).groups())
calls=Path('calls').read_text().splitlines()
report=dict(rust=os.environ['EXACT3_PIN'],compiler=os.environ['K_PIN'],host=platform.platform(),
            rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
            rung1=dict(commands=['laser verify migration.lsrk --lean --target=native64',
                                'laser build migration.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libmigration.a',
                                'laser build migration.lsrk --lean --release --target=wasm32'],
                       approved=approved,residual=total-approved),
            rung2=dict(commands=['cargo build --offline --locked --release -p contract-syntax',
                                './capture','laser test replay.lsrk --json','laser test mutant.lsrk --json'],
                       harvested=len(calls),cases=len(set(row.split('\t')[0] for row in calls)),
                       passed=passed['passed'],refused=bad['failed']))
for target in (Path('.'),d):
    (target/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print(report)
