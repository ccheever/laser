from stage import root, work
from harvest import tree
import json, os, shutil, subprocess, sys

def measure():
    rust=(tree/'web/src/tokens.rs').read_text()
    (work/'stock_routes.rs').write_text(rust[rust.index('type StoredScripts'):rust.index('#[derive(Clone)]\nstruct Shape')])
    shutil.copyfile(root/'oracle/adapter/pages.rs',work/'pages.rs')
    shutil.copyfile(root/'oracle/adapter/storage.rs',work/'storage.rs')
    shutil.copyfile(root/'oracle/scaling.rs',work/'scaling.rs')
    subprocess.run(['rustc','--edition=2021','-O','--extern','design=libdesign.rlib','--extern',
                    'design_storage=libdesign_storage.rlib','scaling.rs'],cwd=work,check=True)
    def sample(impl,mode,n):
        proc=subprocess.Popen(['./scaling',impl,mode,str(n)],cwd=work,stdout=subprocess.PIPE,text=True)
        _,status,usage=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(status)
        assert not proc.returncode,(impl,mode,n)
        return dict(ns=int(proc.stdout.read()),rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
    report={}
    for mode,sizes,arms in [('replace',[0,64,512],['rust','native']),('distinct',[2000,8000,32000],['rust','native','portable'])]:
        rows=report[mode]={}
        for n in sizes:
            samples=rows[n]=[]
            for i in range(3):
                samples.append({arm:sample(arm,mode,n) for arm in (arms if i%2==0 else reversed(arms))})
            print(mode,n,samples,flush=True)
    (root/'scaling.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__': measure()
