"""Hash the isolated replay inputs, including the exact commands run."""
from pathlib import Path
import csv
import hashlib
import json
import os
import shutil
import subprocess


def sweep(file, source, cases, guards, work, env, refresh):
    home = work / file.removesuffix('.lsrk')
    home.mkdir()
    (home/file).write_text(source)
    (home/'cases.inc').write_text(cases)
    (home/'guards.inc').write_text(guards)
    shutil.copyfile('vendor/base/text.lsrk', home/'text.lsrk')
    # A caller may supply a shell initialization file, never a checkout path.
    setup = 'if [ -n "${NAV_SHELL_INIT:-}" ]; then . "$NAV_SHELL_INIT" || exit 1; fi; '
    def stage(inputs):
        return setup + 'cat ' + file + ' ' + inputs + ' > replay.lsrk && "$LASER" test replay.lsrk --pilot-fuel 200000000 --json'
    args = ['kmutate',file,'--root','.','--max','40','--jobs','2',
            '--fast',stage('cases.inc'),'--run',stage('cases.inc guards.inc'),
            '--out','results.tsv']
    hashes = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(home.iterdir())}
    def digest(pin):
        return hashlib.sha256(json.dumps([args, hashes, pin],sort_keys=True).encode()).hexdigest()

    receipt = file+'.json'
    tracked = Path('oracle/mutations') / receipt
    out = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'navigation/mutations'
    out.mkdir(exist_ok=True)
    candidates = [tracked]
    if refresh:
        candidates.insert(0, out / receipt)
    for path in candidates:
        if not path.exists():
            continue
        record = json.loads(path.read_text())
        if record['sha256']==digest(record['compiler']):
            break
    else:
        if not refresh:
            raise RuntimeError(file+' needs ./check.sh survey and updated receipt')
        print('sweeping',file,flush=True)
        result = subprocess.run(args,cwd=home,env=env)
        with (home/'results.tsv').open() as stream:
            rows = list(csv.DictReader(stream,delimiter='\t'))
        pin = os.environ['K_PIN']
        record = dict(command=args,sha256=digest(pin),inputs=hashes,compiler=pin,rows=rows)
        assert result.returncode in (0,1)
    assert record['inputs']==hashes and record['command']==args
    rows = record['rows']
    assert len(rows)==40 and all(r['result'] in ('refused','SURVIVED') for r in rows)
    survivors = [r for r in rows if r['result']=='SURVIVED']
    if refresh:
        (out/receipt).write_text(json.dumps(record,indent=1)+'\n')
    else:
        reasons = Path('mutation-survivors.tsv').read_text()
        for row in survivors:
            key = '\t'.join(row[k] for k in ('file','line','was','became'))
            assert key+'\t' in reasons,key
    return dict(seeded=len(rows),refused=len(rows)-len(survivors),survived=len(survivors),
                sha256=record['sha256'],compiler=record['compiler'])
