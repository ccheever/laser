"""Use the web lead's exact production join, preserving the shared files."""
import os,sys,subprocess,tempfile
from pathlib import Path

def check(work):
    here=Path.cwd()
    os.chdir(here.parent)
    sys.path.insert(0,str(Path('oracle').resolve()))
    try:
        import join
        results=[]
        for optional in [[],['modules']]:
            groups=['sanitize','shapes','active','sources']+optional+['mutation']
            with tempfile.TemporaryDirectory(dir=work) as temp:
                path=join.assemble(groups,Path(temp),{})
                proc=subprocess.run([os.environ['LASER'],'check',path],capture_output=True,text=True)
                output=(proc.stdout+proc.stderr).replace(temp,'$TMPDIR')
                results.append(dict(groups=groups,command='$LASER check $TMPDIR/webjoined.lsrk',
                                    exit=proc.returncode,output=output[:1000]))
        return results
    finally:
        sys.path.pop(0)
        os.chdir(here)

if __name__=='__main__': print(check(Path(os.environ['TMPDIR'])))
