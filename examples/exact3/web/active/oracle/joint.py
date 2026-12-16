"""Stage the group with the actual web providers, in the lead's order."""
from pathlib import Path
import json,os,sys,tempfile

def check(run,d):
    root=Path.cwd()
    dest=Path(tempfile.mkdtemp(dir=d,prefix="joint."))
    sys.path.insert(0,str(root.parent/'oracle'))
    try:
        os.chdir(root.parent)
        import join
        groups=['draw','timers','events','controls','hooks','bindings','active']
        log={}
        unit=join.assemble(groups,dest,log)
        info=run(os.environ['LASER'],'check',unit)
        return dict(groups=groups,files=len(log['sources']),output=info.replace(str(dest),'$JOINT'))
    finally:
        os.chdir(root)
        sys.path.pop(0)

if __name__=='__main__':
    import subprocess
    def run(*args):
        return subprocess.check_output(args,text=True,stderr=subprocess.STDOUT)
    try:
        print(check(run,Path(os.environ['TMPDIR'])))
    except subprocess.CalledProcessError as exc:
        print(exc.output[:1500])
        raise
