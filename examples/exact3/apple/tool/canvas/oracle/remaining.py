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
    # A test can spawn the same binary and embed its failed test report
    # in stdout. Keep only the parent summary for each Cargo target.
    pattern=r'^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored'
    split=re.split(r'^\s*Running (.+?) \(.*\)$',log,flags=re.M)
    targets=list(zip(split[1::2],split[2::2]))
    if label=='doc':
        targets=[('doctests',log)]
    suites=[]
    for target,body in targets:
        totals=re.findall(pattern,body,re.M)
        if totals:
            a,b,c=map(int,totals[-1])
            suites.append(dict(target=target,passed=a,failed=b,ignored=c))
        else:
            suites.append(dict(target=target,error='missing test result'))
    row=dict(command=shlex.join(args),exit=status,suites=suites)
    if status or not suites:
        row['diagnostics']=[]
        for target,body in targets:
            if '... FAILED' not in body and 'test result: FAILED' not in body:
                continue
            messages=[]
            for line in body.splitlines():
                if len(line)>900:
                    error=re.search(r'error\[E[0-9]+\].{0,180}',line)
                    line=line[:350]+' ... '+(error[0] if error else line[-400:])
                if line.startswith(('thread ', 'Error:', 'error:', 'Child process terminated',
                                    'assertion ', 'called ', 'xcrun.py ', 'link apps/')) or ' ... FAILED' in line:
                    messages.append(line)
            row['diagnostics'].append(dict(target=target,messages=messages))
        row['failure']=log[-1800:]
    return row


def remaining(work, statuses=None):
    rows=[record(work,k,None if statuses is None else statuses[k]) for k in ('all','bins','doc')]
    data=dict(compiler_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],
              source_sha256=hashlib.sha256((work/'canvas.lsrk').read_bytes()).hexdigest(),
              commands=rows)
    Path('remaining.json').write_text(json.dumps(data,indent=2)+'\n')
    return all(not r['exit'] and r['suites'] and all('error' not in t for t in r['suites']) for r in rows)
