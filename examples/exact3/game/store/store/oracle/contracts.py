"""Check ABI refusal status and unchanged buffers, including weakened requires."""
import os
import json
import subprocess
from pathlib import Path

edits = [('allocator',24,'index<a.len','index<=a.len'),
         ('allocator',25,'a.free<a.len','a.free<=a.len'),
         ('allocator',26,'a.retired<=a.free','true'),
         ('column',31,'row<stamps.len','row<=stamps.len')]


def check(here, work):
    folder=work/'contracts'
    folder.mkdir(parents=True,exist_ok=True)
    env=dict(os.environ,CONTRACT_BINDINGS=str(folder/'abi/bounds.rs'),TMPDIR=str(folder))
    paths=['../types','../base/page/table','allocator','change','column']
    source='\n'.join((here/(name+'.lsrk')).read_text() for name in paths)
    unit=folder/'bounds.lsrk'
    cmd=[env['LASER'],'build',unit,'--lean','--release','--emit-abi',folder/'abi',
         '--static-lib',folder/'libbounds.a','--json']
    link=['rustc','--edition=2021',here/'oracle/contracts.rs','-L',folder,'-lstatic=bounds','-o',folder/'probe']
    rejected=[]
    for fault in [None]+edits:
        code=source
        if fault:
            name,line,old,new=fault
            assert old in (here/(name+'.lsrk')).read_text().splitlines()[line-1]
            assert source.count('requires '+old)==1
            code=source.replace('requires '+old,'requires '+new)
        unit.write_text(code)
        info=json.loads(subprocess.check_output(cmd,env=env,text=True))
        assert info['ok'] and info['verification_mode']=='lean4'
        subprocess.run(link,env=env,check=True)
        out=subprocess.run([folder/'probe'],env=env,text=True,stderr=subprocess.PIPE)
        if fault:
            assert out.returncode and name+' boundary' in out.stderr, (fault,out.stderr)
            rejected.append(name+':'+str(line))
        else:
            assert out.returncode==0, out.stderr
    return dict(rejected=rejected, commands=[' '.join(map(str,c)).replace(env['LASER'],'$LASER')
                .replace(str(folder),'$WORK').replace(str(here),'.') for c in [cmd,link,[folder/'probe']]])


if __name__=='__main__':
    print(check(Path.cwd(), Path(os.environ['CARGO_TARGET_DIR']).resolve().parent))
