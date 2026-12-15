import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess as sp
import sys
import tempfile

import harvest
import replay

env = os.environ
laser = env['LASER']
faults = {
    'shrink':[
        ('tags[kept[start]]<=1','tags[kept[start]]<1'),
        ('tags[kept[i]]==5','tags[kept[i]]==4'),
        ('tags[kept[i]]==3','tags[kept[i]]==2'),
        ('job[4]==n','job[4]>=n'),
        ('job[2]/2+job[2]%2','1'),
        ('tags[event]==5 or tags[event]==3','tags[event]==5'),
        ('reply==0: return 5','reply==0: return 1'),
        ('tags[job[11]]<=1','tags[job[11]]<1'),
        ('reply==2: return 7','reply==2: return 0'),
        ('job[9]==0: job[10]+=1','job[9]==1: job[10]+=1'),
        ('job[3]+=job[2]','job[3]+=1'),
    ]
}

def check(build, unit, portable):
    path = Path(unit+'.lsrk')
    text = path.read_text()
    stats = dict(source_sha256=hashlib.sha256(text.encode()).hexdigest())
    out = build/unit
    out.mkdir()
    flags = ['--lean','--release','--json']
    obj = json.loads(sp.check_output([laser,'build',path,*flags,'--emit-abi',out/'abi',
                                      '--static-lib',out/('lib'+unit+'.a')]))
    assert obj['ok'] and obj['verification_mode']=='lean4'
    stats.update(approved=obj['lean_approved'],residual=obj['lean_total']-obj['lean_approved'])
    if not portable:
        data,info = getattr(harvest,unit)(out,1_000_000)
        assert data==Path('oracle',unit+'.hex').read_bytes(), f'{unit} vectors changed'
        stats.update(oracle=info,vector_sha256=hashlib.sha256(data).hexdigest())
        print(unit,info,flush=True)
    tests = getattr(replay,unit)()
    src = out/'replay.lsrk'
    src.write_text(text+'\n'+tests)
    result = json.loads(sp.check_output([laser,'test',src,'--json']))
    assert result['ok'] and result['passed'] and len(result['arms'])==3
    wasm = out/'replay.wasm'
    sp.check_output([laser,'build',src,*flags,'--target=wasm32','-o',wasm])
    count = int(sp.check_output(['node','../oracle/wasm.js',wasm]))
    assert count==result['passed']
    stats.update(tests=count,arms=result['arms'],wasm=count,refused=[])
    for before,after in faults[unit]:
        assert before in text
        src.write_text(text.replace(before,after,1)+'\n'+tests)
        trial=sp.run([laser,'test',src,'--json'],capture_output=True,timeout=60)
        if not (trial.returncode and b'"failed":' in trial.stdout and json.loads(trial.stdout)['failed']):
            raise RuntimeError((before,after,trial.stderr[:500]))
        stats['refused'].append([before,after])
    print(unit, count, 'tests per arm and Wasm,',len(stats['refused']),'faults rejected',flush=True)
    return stats

def main():
    portable=sys.argv[1:]==['k']
    evidence=dict(compiler=env['K_PIN'],exact3=env['EXACT3_PIN'],host=platform.platform(),
                  commands=['./check.sh'],modules={})
    with tempfile.TemporaryDirectory(dir=env['TMPDIR']) as tmp:
        for unit in faults:
            evidence['modules'][unit]=check(Path(tmp),unit,portable)
    if not portable:
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__':
    main()
