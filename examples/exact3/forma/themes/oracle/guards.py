"""Exercise each compiled binding through the integrated public or private API."""
from pathlib import Path
import os,re,subprocess
local=Path('themes/oracle')
def build(c,folder,linked):
    c.write(folder/'forma/examples/theme_guards.rs',(local/'guards.rs').read_text())
    env={'FORMA_ABI':str(c.abi)} if linked else {}
    c.cargo(folder,'build','-p','exact-forma','--example','theme_guards',env=env)
    return (c.target_dir/'integrated' if linked else c.target_dir)/'release/examples/theme_guards'

def observe(exe,skip=''):
    env=dict(os.environ,FORMA_SKIP=skip)
    p=subprocess.run([exe],env=env,capture_output=True,timeout=90)
    if p.returncode:
        assert skip and b'panicked at' in p.stderr,(skip,p.stderr[:600])
        return None
    return p.stdout

def compare(c,stock):
    target=c.work/'integrated'
    baseline=observe(build(c,stock,False))
    bindings=target/'laser-forma/src/lib.rs'
    original=bindings.read_text()
    changed=original
    names=[]
    for p in sorted(local.parent.glob('*.lsrk'))+[Path('exchange/winners.lsrk')]:
        for fn in re.findall(r'(?m)^pub fn (\w+)\(',p.read_text()):
            if p.parent.name=='exchange' and fn!='forma_import_winners':continue
            names.append(fn)
            hook='    if std::env::var("FORMA_SKIP").as_deref()==Ok("'+fn+'"){return Ok(Default::default())}\n'
            changed,n=re.subn(r'(?m)^pub fn '+fn+r'\(.*\{\n',lambda m:m[0]+hook,changed)
            assert n==1,fn
    calls=set(re.findall(r'k::(forma_\w+)\(',''.join(p.read_text() for p in (local/'adapter').glob('*.rs'))))
    assert set(names)==calls,set(names)^calls
    c.write(bindings,changed)
    try:
        exe=build(c,target,True)
        control=observe(exe)
        if control!=baseline:
            for i,(a,b) in enumerate(zip(control.splitlines(),baseline.splitlines())):
                if a!=b:raise AssertionError((i,a[:260],b[:260]))
            raise AssertionError((len(control),len(baseline)))
        detected={}
        for fn in names:
            output=observe(exe,fn)
            if control!=output:detected[fn]='panic' if output is None else 'output'
        assert set(detected)==set(names),sorted(set(names)-set(detected))
        c.stage['skipped_bindings']=detected
    finally:
        c.write(bindings,original)
