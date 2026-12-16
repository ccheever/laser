"""Reproduce the six changes accepted by the reviewer's vector command."""
import os, shutil, subprocess, sys, tempfile
from pathlib import Path

changes = {
    'm02': ('style', 'c==41 and depth>0', 'c==41 and depth>1'),
    'm03': ('lint', 'if kind==34 or kind==35:', 'if kind==34:'),
    'm04': ('lint', '(views and (flags&2)!=0)', '(flags&2)!=0'),
    'm06': ('warnings', 'for rank in 0..<4:', 'for rank in 0..<3:'),
    'm09': ('style', 'else if count<=65535: count=', 'else: count='),
    'm14': ('warnings', 'cl_wl_len(d:, i: back)==0', 'cl_wl_len(d:, i: back)==1'),
}

def refuse(group, work):
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        copy=Path(tmp)/group.name
        shutil.copytree(group,copy)
        env=dict(os.environ,CD_LOWER=str(group.parent),CD_TRIAL='audit')
        def check():
            return subprocess.run([sys.executable,'-B','oracle/check.py','probe'],cwd=copy,env=env)
        check().check_returncode()
        for name,(stem,before,after) in changes.items():
            path=copy/(stem+'.lsrk')
            original=path.read_text()
            assert original.count(before)==1
            path.write_text(original.replace(before,after))
            result=check()
            # Only a vector mismatch or a trap from the exported batch counts.
            # The compiler, C linker, and unchanged control must succeed.
            if result.returncode!=2:
                raise RuntimeError(f'{name} replay returned {result.returncode}')
            print(name,'refused by replay',flush=True)
            path.write_text(original)
    return list(changes)
