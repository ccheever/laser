#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
python3 - <<'PY'
"""Count entry to implementation bodies during a separate native replay."""
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import subprocess

out=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'forma-export'
replay=out/'replay.lsrk'
work=out/'reach'
work.mkdir(exist_ok=True)
data=json.loads(subprocess.check_output([os.environ['LASER'],'build',replay,
    '--release','--lean','--emit-abi',work,'--static-lib',work/'libreplay.a','--json']))
assert data['ok'] and data['verification_mode']=='lean4'
body=replay.read_text()
names={}
for path in sorted(Path('.').glob('*.lsrk')):
    text=re.sub(r"(?m)^from .*\n","",path.read_text())
    assert body.count(text)==1,path
    for name in re.findall(r'^(?:pub )?fn (\w+)\(',text,re.M):
        assert name not in names
        names[name]=path.name
assert names
source=(work/'replay.c').read_text()
driver=['int main(void) {','uint32_t result=0;','if(laser_main(&result)!=0 || result!=0) return 1;']
for index,name in enumerate(names):
    signature=r'^(?:static )?uint32_t laser_'+name+r'\([^\n]*\) \{$'
    source,n=re.subn(signature,lambda m: m[0]+f'\n    ++calls[{index}];',source,flags=re.M)
    assert n==1,name
    driver.append(f'printf("{name} %llu\\n",calls[{index}]);')
driver+=['return 0;','}']
program=work/'counted.c'
program.write_text('#include <stdio.h>\nstatic unsigned long long calls['+str(len(names))+'];\n'+source+'\n'+'\n'.join(driver)+'\n')
binary=work/'counted'
cc=shlex.split(os.environ.get('CC','clang'))
subprocess.run([*cc,'-std=c11','-O1','-ffp-contract=off',program,'-lm','-o',binary],check=True)
raw=subprocess.check_output([binary],text=True)
hits={key:int(count) for key,count in (line.split() for line in raw.splitlines())}
assert set(names)==set(hits)
report=dict(compiler_pin=os.environ['K_PIN'],compiler=cc,
    probe_sha256=hashlib.sha256(replay.read_bytes()).hexdigest(),
    script_sha256=hashlib.sha256(Path('trace.sh').read_bytes()).hexdigest(),
    files=len(set(names.values())),functions=len(names),entered=sum(n>0 for n in hits.values()),
    missing=[name for name,n in hits.items() if n==0],calls=hits)
(work/'reach.json').write_text(json.dumps(report,indent=2)+'\n')
print(report['entered'],'of',report['functions'],'functions entered, missing',report['missing'])
assert not report['missing']
PY
