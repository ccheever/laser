from pathlib import Path
import os,sys,subprocess,shutil

def verify(work):
    dest=work/'web_join'
    if dest.exists():shutil.rmtree(dest)
    dest.mkdir()
    cwd=Path.cwd()
    sys.path.insert(0,str((cwd.parent/'oracle').resolve()))
    os.chdir('..')
    try:
        from join import assemble
        log={}
        groups=['chunks','sanitize','images','records','output']
        src=assemble(groups,dest,log)
        subprocess.run([os.environ['LASER'],'check',src],check=True)
        return dict(groups=groups,sources=len(log['sources']),sha256=log['sha256']['webjoined.lsrk'])
    finally:
        os.chdir(cwd)

if __name__=='__main__': print(verify(Path(os.environ['TMPDIR'])))
