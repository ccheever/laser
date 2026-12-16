import json, os, re, shutil, subprocess, sys
from pathlib import Path as P
work=P(os.environ['CARGO_TARGET_DIR']).resolve()/'forma_view'
tree=work/'reference'
rust=P(os.environ['RUST_TREE']).resolve()
src=tree/'contract/cli/src'
def stage():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=lambda d,n:['target','.git'] if P(d)==rust else [])
        subprocess.run(['git','init','-q'],cwd=tree,check=True)
        subprocess.run(['git','add','-f','.'],cwd=tree,check=True)
    for f in ('forma_answers','forma_base','forma_explain','forma_packages','main'):
        path=src/(f+'.rs')
        orig=rust/'contract/cli/src'/path.name
        if path.read_bytes()!=orig.read_bytes():shutil.copyfile(orig,path)
    for f in [src/'fv.rs',src/'fv_bindings.rs',src.parent/'build.rs']:
        assert not (rust/f.relative_to(tree)).exists()
        f.unlink(missing_ok=True)
def environment():
    temp=work.parent.parent/'fvtemp'
    temp.mkdir(exist_ok=True)
    return dict(os.environ,CARGO_TARGET_DIR=str(tree/'target'),TMPDIR=str(temp),FV_LIB=str(work),
                CARGO_PROFILE_TEST_DEBUG='0',RUST_MIN_STACK='16777216')
def suite(label):
    cmd=['cargo','test','--locked','--offline','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']
    log=work/(label+'.log')
    with log.open('w') as output:
        result=subprocess.run(cmd,cwd=tree,env=environment(),stdout=output,stderr=subprocess.STDOUT)
    data=log.read_text(errors='replace')
    pairs=re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',data,re.M)
    counts={s:sum(v==s for _,v in pairs) for s in ('ok','FAILED','ignored')}
    print(label,result.returncode,counts)
    if not pairs: raise RuntimeError(data[-1500:])
    return dict(command=' '.join(cmd),exit=result.returncode,counts=counts,failures=sorted(n for n,s in pairs if s=='FAILED'))
if __name__=='__main__':
    stage()
    (work/'stock.json').write_text(json.dumps(suite('stock')))
