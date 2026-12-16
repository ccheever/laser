"""Build only the packages under test, with the original versions and test sources."""
from pathlib import Path
import json, os, re, shutil, subprocess, tempfile
ROOT=Path(__file__).resolve().parents[1]
API=Path(os.environ.get('OBS_API',ROOT.parent)).resolve()
if not os.environ.get('CARGO_TARGET_DIR'):
    os.environ['CARGO_TARGET_DIR']=tempfile.mkdtemp(prefix='observe-')
OUT=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'observe'
os.environ.setdefault('LASER_CACHE_DIR',str(OUT/'cache'))
OUT.mkdir(exist_ok=True,parents=True)
os.environ['TMPDIR']=str(OUT)
os.environ['CARGO_NET_OFFLINE']='true'
RUST=Path(os.getenv('RUST_TREE','.')).resolve()
LASER=os.environ['LASER']

def run(*args,cwd=OUT,env=None):
    if args[0]==LASER and args[1]=='test' and os.uname().sysname=='Darwin':
        env=dict(os.environ,CCC_OVERRIDE_OPTIONS='x-fuse-ld=lld')
    p=subprocess.run(args,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if p.returncode:
        print(p.stdout[-4000:],flush=True)
        p.check_returncode()
    return p.stdout

def completed_test(path):
    result=json.loads(run(LASER,'test',path,'--json'))
    assert result['ok'] and not result['entry_errors'] and len(result['arms'])==3
    entry,=result['entries']
    assert Path(entry['path']).resolve()==path.resolve() and entry['status']=='complete'
    assert len(entry['tests'])==result['passed']>0
    assert all(case['status']=='passed' for case in entry['tests'])
    entry['path']=path.name
    return result

def workspace(name):
    dst=OUT/name
    dst.mkdir(exist_ok=True)
    for folder in ['layout/unit','layout/api','layout/grid','tools/browser']:
        shutil.copytree(RUST/folder,dst/folder,dirs_exist_ok=True)
    orig=(RUST/'Cargo.toml').read_text()
    (dst/'Cargo.toml').write_text('[workspace]\nmembers=["layout/unit","layout/api","layout/grid"]\nresolver="2"\n'+
        orig[orig.index('[workspace.package]'):orig.index('# ibex3 crates')]+orig[orig.index('[profile.release]'):])
    lock=(RUST/'Cargo.lock').read_text()
    (dst/'Cargo.lock').write_text(lock)
    # Only prune unrelated workspace members. No builds during resolution.
    run('cargo','metadata','--offline','--format-version','1',cwd=dst)
    for p in (dst/'Cargo.lock').read_text().split('[[package]]')[1:]:
        assert p.split('dependencies =')[0].strip() in lock,p
    return dst

def replace_fn(src,fn,change,start=0):
    left=src.index('{',src.index('fn '+fn+'(',start))
    i=left+1
    depth=1
    while depth:
        depth+=(src[i]=='{')-(src[i]=='}')
        i+=1
    return src[:left+1]+change(src[left+1:i-1])+src[i-1:]

def suite(work,package,env=None,extra=()):
    cmd=['cargo','test','--offline','--locked','-p',package,*extra,'--','--include-ignored','--test-threads=1']
    log=OUT/(work.name+'-'+package+'.log')
    with log.open('w') as f:
        p=subprocess.run(cmd,cwd=work,env=dict(os.environ,CARGO_TARGET_DIR=str(OUT/('build-'+work.name)),**(env or {})),
                         stdout=f,stderr=subprocess.STDOUT)
    text=log.read_text()
    if p.returncode:
        print(text[-3500:],flush=True)
        p.check_returncode()
    counts=re.findall(r'test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored',text)
    assert counts
    result=dict(command=' '.join(cmd),passed=sum(int(x[0]) for x in counts),ignored=sum(int(x[2]) for x in counts),failed=0)
    print(work.name,result,flush=True)
    return result
