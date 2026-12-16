from bootstrap import w
import os, re, shutil, subprocess

def bypass():
    folder=w/'bypass'
    (folder/'abi').mkdir(exist_ok=True,parents=True)
    for name in ('wire.rs','wide.rs','names.rs','seed_patches.rs'):
        shutil.copyfile('oracle/adapter/'+name,folder/name)
    shutil.copyfile('oracle/bypass.rs',folder/'main.rs')
    original=(w/'abi/seeds.rs').read_text()
    pattern=r'^pub fn (at_\w+)\(.*? -> Result<(bool|i64), LaserError> \{$'
    def insert(m):
        value='false' if m[2]=='bool' else '0'
        return m[0]+f'\n    if std::env::var("BYPASS").as_deref()==Ok("{m[1]}") {{ return Ok({value}) }}'
    (folder/'abi/seeds.rs').write_text(re.sub(pattern,insert,original,flags=re.M))
    env=dict(os.environ,SEEDS_WORK=str(folder))
    subprocess.run(['rustc','--edition=2021','main.rs','-L',f'native={w}','-l','static=seeds'],cwd=folder,env=env,check=True)
    subprocess.run(['./main'],cwd=folder,env=env,check=True)
    refused=[]
    for name,_ in re.findall(pattern,original,re.M):
        run=subprocess.run(['./main'],cwd=folder,env=dict(env,BYPASS=name),capture_output=True,timeout=30)
        if run.returncode==0 or b'panicked' not in run.stderr: raise ValueError('missed bypass '+name)
        refused.append(name)
    assert len(refused)==14 and "at_seed_failure_text" in refused
    return refused
