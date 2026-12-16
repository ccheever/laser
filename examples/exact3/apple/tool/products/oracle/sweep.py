"""Bounded surveys run a file's fixed tests without Cargo or unrelated jobs."""
from pathlib import Path
import subprocess, os, json, hashlib, sys, tempfile, shutil
import check, dispatch

def inputs(path):
    if path=='directory.lsrk':
        tests=check.paths(Path('oracle/paths.tsv').read_text().splitlines())
        files=['vendor/base/007/text.lsrk',path]
    elif path=='entries.lsrk':
        tests=dispatch.tests(check.lit)
        files=['vendor/base/007/text.lsrk','directory.lsrk',path]
    elif path=='assembly.lsrk':
        import features, assembly
        tests=Path('oracle/features.lsrk').read_text()+assembly.tests(check.lit)
        files=['vendor/base/007/text.lsrk','directory.lsrk','fixtures.lsrk','session.lsrk','features.lsrk',path]
    elif path=='staging.lsrk':
        import features, assembly, staging
        tests=Path('oracle/features.lsrk').read_text()+Path('oracle/assembly.lsrk').read_text()+staging.tests(check.lit)
        files=['vendor/base/007/text.lsrk','directory.lsrk','fixtures.lsrk','session.lsrk','features.lsrk','assembly.lsrk',path]
    elif path=='features.lsrk':
        import features
        tests=features.tests(check.lit)
        files=['vendor/base/007/text.lsrk','directory.lsrk','fixtures.lsrk',path]
    else:
        import jobs
        files,tests=jobs.replay(path,check.lit)
    return files,tests

def identity(files,tests):
    digest=hashlib.sha256(tests.encode())
    for path in files:
        digest.update(Path(path).read_bytes())
    digest.update(Path('oracle/sweep.py').read_bytes())
    return dict(pin=os.environ['K_PIN'],sha256=digest.hexdigest())

def sweep(path):
    files,tests=inputs(path)
    stamp=identity(files,tests)
    work=check.work
    target=work/(path+'.tsv')
    with tempfile.TemporaryDirectory(dir=work) as folder:
        d=Path(folder)
        shutil.copy(path,d)
        (d/'prefix').write_text('\n'.join(Path(f).read_text() for f in files if f!=path)+'\n')
        (d/'tests').write_text('\n'+tests)
        cmd=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
             'if [ -n "$AT_SDKROOT" ]; then export SDKROOT="$AT_SDKROOT"; fi; '
             'cat prefix '+path+' tests > run.lsrk && "$LASER" test run.lsrk --json')
        command=['kmutate',path,'--root','.','--jobs','1','--max','40','--run',cmd,'--out',str(target)]
        with (work/(path+'.log')).open('w') as output:
            proc=subprocess.run(command,cwd=d,stdout=output,stderr=subprocess.STDOUT)
        print(path,proc.returncode,target,flush=True)
        if stamp!=identity(files,tests): raise ValueError('inputs changed during survey')
        if not target.exists(): raise ValueError('missing sweep')
        Path('oracle/'+path+'.json').write_text(json.dumps(dict(stamp,output=target.read_text().splitlines()),indent=2)+'\n')

if __name__=='__main__':
    for file in sys.argv[1:]: sweep(file)
