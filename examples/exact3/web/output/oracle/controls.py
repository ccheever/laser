"""Replay selected failed integration cases on an unmodified workspace."""
import json, os, re, subprocess, sys
from pathlib import Path
from integration import cargo_path, counts

def failed(text):
    entries={}
    for section in re.split(r'(?m)(?=^     Running )',text):
        name=re.match(r'     Running tests/([^ ]+)\.rs ',section)
        if not name: continue
        for key,body in re.findall(r"(?ms)^---- ([^\n]+) stdout ----\n(.*?)(?=^---- |^failures:|\Z)",section):
            # Omit the variable thread ID. Keep the actual diagnostics and values.
            body=re.sub(r"(?m)^thread '.*?' \(\d+\) panicked at ", "",body.strip())
            body=re.sub(r"(?m)^note: run with .*backtrace.*$","",body)
            entries[name[1],key]=body.strip()
    return entries

def control(stock,work,selection,suffix=""):
    command=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-static-web']
    for target in sorted({t for t,_ in selection}): command+=['--test',target]
    command+=['--','--test-threads=1','--exact',*sorted({k for _,k in selection})]
    prefix=(['sandbox-exec','-p','(version 1)(allow default)(deny network* (local ip) (remote ip))']
            if sys.platform=='darwin' else ['python3',str(Path('oracle/offline.py').resolve())])
    env=dict(os.environ,PATH=cargo_path(work),CARGO_NET_OFFLINE='true',CARGO_PROFILE_TEST_DEBUG='0',
             NODE_OPTIONS='--require="'+str(Path('oracle/tempdir.cjs').resolve())+'"')
    logfile=work/('controls'+suffix+'.log')
    with logfile.open('w') as log:
        code=subprocess.run(prefix+command,cwd=stock,env=env,stdout=log,stderr=subprocess.STDOUT).returncode
    text=logfile.read_text(errors='replace')
    actual=failed(text)
    result=counts(text)
    result.update(exit=code,command=command)
    for state in ['same','different','missing']:
        result[state]=['/'.join(key) for key,body in selection.items() if
                       ('missing' if key not in actual else 'same' if body==actual[key] else 'different')==state]
    print(result)
    Path('oracle/stock-controls'+suffix+'.json').write_text(json.dumps(result,indent=2)+'\n')
    text=text.replace(str(stock),'$STOCK').replace(str(work),'$TMPDIR')
    text=text.replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(str(Path.home()),'$HOME')
    Path('oracle/stock-controls'+suffix+'.txt').write_text('\n'.join(s.rstrip() for s in text.splitlines()).strip()+'\n')

if __name__=='__main__':
    stock,source=map(Path,sys.argv[1:3])
    exclude=set(sys.argv[3:])
    selected={k:v for k,v in failed(source.read_text(errors='replace')).items() if k[0] not in exclude}
    assert selected
    control(stock,Path(os.environ['TMPDIR']),selected)
