"""Compile the pinned Value oracle as an offline standalone package."""
import json,os,shutil,subprocess,re
from stage import root,work
from harvest import tree

def compile_probe():
    folder=work/'value-oracle'
    src=folder/'src'
    src.mkdir(parents=True,exist_ok=True)
    lock=(tree/'Cargo.lock').read_text()
    version=re.search(r'name = "serde_json"\nversion = "([^"]+)"',lock)[1]
    (folder/'Cargo.toml').write_text(f'''[package]
name="web-design-values"
version="0.0.0"
edition="2021"
[dependencies]
serde_json="={version}"
[workspace]
''')
    shutil.copyfile(tree/'Cargo.lock',folder/'Cargo.lock')
    shutil.copyfile(root/'oracle/value_probe.rs',src/'main.rs')
    for f in ['payload.rs','table.rs']:
        shutil.copyfile(root/'oracle/adapter'/f,src/f)
    # Derive a local lock from the workspace lock before the locked build.
    args=['cargo','metadata','--offline','--format-version=1']
    metadata=json.loads(subprocess.check_output(args,cwd=folder))
    assert [p['version'] for p in metadata['packages'] if p['name']=='serde_json']==[version]
    binary=None
    cmd=['cargo','rustc','--offline','--locked','--release','--message-format=json','--',
         '--extern','design='+str(work/'libdesign.rlib')]
    for line in subprocess.check_output(cmd,cwd=folder,text=True).splitlines():
        msg=json.loads(line)
        if msg.get('executable'): binary=msg['executable']
    return binary,version

def bench():
    from boundary import measure
    binary,_=compile_probe()
    measure('values',binary)

def check():
    binary,version=compile_probe()
    report=json.loads(subprocess.check_output([binary],cwd=work,text=True))
    assert min(report.values())>=1000000
    print('JSON',version,report,flush=True)
    return dict(serde_json=version,comparisons=report)

if __name__=='__main__': check()
