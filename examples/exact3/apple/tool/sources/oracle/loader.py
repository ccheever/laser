"""Run the no-argument helper even when the simulator tests that use it are ignored."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
from integrate import environment

def check(work):
    tree=Path(os.environ['RUST_TREE']).resolve()
    cmd=['cargo','build','--offline','--locked','-p','exact-apple-tool','--lib','--message-format=json']
    def call(tag,ref,env):
        directories=set()
        logs=subprocess.check_output(cmd,cwd=ref,env=env,text=True)
        for line in logs.splitlines():
            row=json.loads(line)
            if row['reason']!='compiler-artifact': continue
            for name in row['filenames']:
                directories.add(Path(name).parent)
                if name.endswith('.rlib') and row['target']['name']=='exact_apple_tool':
                    library=name
        args=['rustc','--edition=2021','oracle/loader.rs','--extern','exact_apple_tool='+library]
        for path in sorted(directories):
            args+=['-L','dependency='+str(path)]
        binary=work/('loader-'+tag)
        subprocess.run([*args,'-o',binary],env=dict(env,RUST_TREE=str(ref)),check=True)
        return subprocess.check_output([binary],env=env)
    stock=call('stock',tree,os.environ.copy())
    linked=call('linked',work/'reference',environment(work))
    assert stock==linked, 'loader helper changed'
    return dict(command=' '.join(cmd),driver='rustc --edition=2021 oracle/loader.rs (Cargo artifact paths)',
                helper='images/links.rs loader_links',bytes=len(stock),sha256=hashlib.sha256(stock).hexdigest())
