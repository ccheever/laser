"""Resolve exactly the libraries Cargo selected for this compilation."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys


def bench(run,tree,target,work,here):
    log=run('cargo','build','--offline','--locked','--release','--message-format=json',
            '-p','contract-lower','-p','contract-syntax',cwd=tree)
    libs={}
    directories=set()
    for line in log.splitlines():
        if not line.startswith('{'): continue
        msg=json.loads(line)
        if msg['reason']!='compiler-artifact': continue
        for path in map(Path,msg['filenames']):
            if path.suffix not in ('.rlib','.so','.dylib'): continue
            directories.add(path.parent)
            if path.suffix=='.rlib' and msg['target']['name'] in ('contract_lower','contract_syntax'):
                libs[msg['target']['name']]=path
    run('rustc','--crate-name','cl_ffi','--edition=2024','--crate-type=rlib','abi/rows.rs',
        '-O','-L','.','-l','static=rows')
    args=[]
    for d in sorted(directories): args+=['-L',f'dependency={d}']
    for lib in ['contract_lower','contract_syntax']:
        args+=['--extern',f'{lib}={libs[lib]}']
    shutil.copyfile(here/'bench.rs',work/'bench.rs')
    run('rustc','--edition=2024','-O','-C','panic=abort','bench.rs','--extern','cl_ffi=libcl_ffi.rlib',*args)
    p=subprocess.Popen(['./bench'],cwd=work)
    pid,status,usage=os.wait4(p.pid,0)
    p.returncode=os.waitstatus_to_exitcode(status)
    assert p.returncode==0
    rss=usage.ru_maxrss
    print('peak RSS (KiB)',rss//1024 if sys.platform=='darwin' else rss)
