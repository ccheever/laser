"""Exercise each compiled binding through the integrated public or private API."""
from pathlib import Path
import os,re,subprocess,shutil
local=Path('exchange/oracle')
read="""
pub(crate) fn guard(decls:&[Decl],names:&Names,literal:&dyn Fn(&str)->Option<String>)->(Option<(String,String)>,usize){
    let winners=decls.iter().enumerate().flat_map(|(i,d)|d.3.iter().map(move|t|((t.clone(),d.1.clone()),i))).collect();
    let read=Read{decls,winners,names,literal,memo:Default::default()};
    read.seen(&(None,false),"--a")
}
"""
def build(c,folder,linked):
    src=folder/'forma/src'
    dst=folder/'forma/examples/exchange_guards'
    if dst.exists():shutil.rmtree(dst)
    shutil.copytree(src,dst)
    mod=dst/'import/mod.rs'
    code=mod.read_text().replace("pub(super) fn ","pub(crate) fn ")
    for name in ['engine','landing','kinds','reach']:
        code=re.sub(r'(?m)^mod '+name+';',r'pub(crate) mod '+name+';',code)
        path=dst/'import'/(name+'.rs')
        data=path.read_text().replace('pub(super) fn ','pub(crate) fn ').replace('pub(super) struct ','pub(crate) struct ')
        if name=='engine':
            data=data.replace('#[cfg(test)]\nstruct Read','struct Read').replace("#[cfg(test)]\nimpl Read","impl Read")+read
        c.write(path,data)
    c.write(mod,code)
    c.write(dst/'main.rs',(src/'lib.rs').read_text()+'\n'+(local/'guards.rs').read_text())
    env={'FORMA_ABI':str(c.abi)} if linked else {}
    c.cargo(folder,'build','-p','exact-forma','--example','exchange_guards',env=env)
    return (c.target_dir/'integrated' if linked else c.target_dir)/'release/examples/exchange_guards'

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
    for p in sorted(local.parent.glob('*.lsrk')):
        for fn in re.findall(r'(?m)^pub fn (\w+)\(',p.read_text()):
            names.append(fn)
            hook='    if std::env::var("FORMA_SKIP").as_deref()==Ok("'+fn+'"){return Ok(Default::default())}\n'
            changed,n=re.subn(r'(?m)^pub fn '+fn+r'\(.*\{\n',lambda m:m[0]+hook,changed)
            assert n==1,fn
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
