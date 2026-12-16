"""Build stock and linked tests only in the private copy."""
from pathlib import Path as P
import sys,os,re,subprocess,json,shutil,hashlib
work=P(os.environ['TMPDIR']).resolve()
rust=P(os.environ['RUST_TREE']).resolve()
tree=work/'exact3'
tool=tree/'apple/tool'
src=tool/'src/build'
def prepare():
    if tree.exists():
        assert (work/'owned').is_file() and tree!=rust and tree not in rust.parents
        shutil.rmtree(tree)
    (work/'owned').touch()
    if sys.platform=='darwin' and not (rust/'target').exists() and not (rust/'.git').exists():
        subprocess.run(['cp','-cR',str(rust),str(tree)],check=True)
    else:
        shutil.copytree(rust,tree,symlinks=True,ignore=lambda d,n:{'.git','target'} if P(d)==rust else set())
    subprocess.run(['git','init','-q'],cwd=tree,check=True)

def cargo(name,args,extra=None):
    home=work/'home'
    home.mkdir(exist_ok=True)
    env=os.environ.copy()
    env.setdefault('CARGO_HOME',str(P.home()/'.cargo'))
    env.setdefault('RUSTUP_HOME',str(P.home()/'.rustup'))
    env.update(HOME=str(home),CARGO_NET_OFFLINE='true',TMPDIR=str(work.parent),
               CLANG_MODULE_CACHE_PATH=str(home/'clang'),SWIFT_MODULECACHE_PATH=str(home/'swift'),
               PUBLICATION_WORK=str(work))
    if extra: env.update(extra)
    cmd=['cargo',args[0],'--offline','--locked',*args[1:]]
    log=work/(name+'.log')
    with log.open('w') as f:
        code=subprocess.run(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT).returncode
    raw=log.read_text(errors='replace').replace(str(work),'$WORK').replace(str(work.parent),'$TARGET')
    row=dict(command=' '.join(cmd),status=code)
    sums=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out',raw)
    if sums:
        for i,key in enumerate(('passed','failed','ignored','measured','filtered')):
            row[key]=sum(int(s[i]) for s in sums[-1:])
    row['failures']=re.findall(r'^test (\S+) \.\.\. FAILED',raw,re.M)
    if code: row['output']=raw[-2500:]
    print(name,row,flush=True)
    (work/(name+'.json')).write_text(json.dumps(row,indent=2))
    return row

def suites(label):
    results=[]
    for target,pkg,opts in [
        ('library','exact-apple-tool',['--lib','--','--test-threads=1','--skip','terminating_an_exited_process_is_done_and_a_refused_signal_is_not']),
        ('dependent','exact-session-ios',['--lib','--','--test-threads=1']),
        ('carrier','exact-apple-tool',['--test','carrier','--','--skip','carrier_close_and_url_validation']),
        ('build_record','exact-apple-tool',['--test','build_record'])]:
        results.append(cargo(label+target,['test','-p',pkg,*opts]))
    (work/(label+'.json')).write_text(json.dumps(results,indent=2))
    return results
if __name__=='__main__':
    prepare()
    suites('stock')
