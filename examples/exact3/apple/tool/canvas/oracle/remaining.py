"""Run other Cargo targets after the library gate stops the package run."""
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import subprocess


def record(work, label, status):
    options={'all':['--test','*'],'bins':['--bins'],'doc':['--doc']}[label]
    args=['cargo','test','--offline','--locked','-p','exact-apple-tool',
          *options,'--no-fail-fast','--','--test-threads=2']
    path=work/f'linked-{label}.log'
    if status is None:
        env=dict(os.environ,CARGO_TARGET_DIR=str(work/'linked'),CANVAS_ARCHIVE=str(work))
        if env.get('CANVAS_XCODE'):
            env['CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER']='env DEVELOPER_DIR='+env['CANVAS_XCODE']
        print('Running',shlex.join(args),flush=True)
        with path.open('w') as stream:
            status=subprocess.run(args,cwd=work/'workspace',env=env,stdout=stream,
                                  stderr=subprocess.STDOUT).returncode
    log=path.read_text().replace(str(work.parent),'$CARGO_TARGET_DIR').replace(str(Path.home()),'$HOME')
    targets=re.findall(r'^\s*Running (.+?) \(.*\)$',log,re.M)
    totals=re.findall(r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored',log,re.M)
    suites=[dict(passed=int(a),failed=int(b),ignored=int(c)) for a,b,c in totals]
    if len(targets)==len(suites):
        for suite,target in zip(suites,targets):
            suite['target']=target
    row=dict(command=shlex.join(args),exit=status,suites=suites)
    if status or not suites:
        row['diagnostics']=[line[:700] for line in log.splitlines() if 'panicked at' in line
                            or ' ... FAILED' in line or line.startswith(('error','Error:','assertion failed'))]
        row['failure']=log[-1800:]
    return row


def remaining(work, statuses=None):
    rows=[record(work,k,None if statuses is None else statuses[k]) for k in ('all','bins','doc')]
    data=dict(compiler_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],
              source_sha256=hashlib.sha256((work/'canvas.lsrk').read_bytes()).hexdigest(),
              commands=rows)
    Path('remaining.json').write_text(json.dumps(data,indent=2)+'\n')
    return all(not r['exit'] and r['suites'] for r in rows)
