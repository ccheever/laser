"""Exercise the selected Pilot vectors, recording invalid probe runs."""
from pathlib import Path
import os,sys,subprocess,tempfile
from fault import select

def main():
    root=Path(os.environ['TMPDIR'])
    path=Path(sys.argv[1])
    with tempfile.TemporaryDirectory(dir=root) as temp:
        os.environ['TMPDIR']=temp
        from suite import assemble,tests
        src=Path(temp)/'probe.lsrk'
        src.write_text(select(path,sys.argv[2]=='quick',assemble()+tests({})))
        result=subprocess.run([root/'pilot',src],capture_output=True,text=True)
        if result.returncode==2:
            import hashlib
            with (root/(path.name+'.rejected')).open('a') as log:
                print(hashlib.sha256(path.read_bytes()).hexdigest(),result.stderr[:130].replace('\n',' '),file=log)
        elif result.returncode not in (0,1):
            with (root/(path.name+'.invalid')).open('a') as log:
                print(result.returncode,result.stderr,file=log)
        if result.returncode: print(result.stderr[:600],file=sys.stderr)
        sys.exit(result.returncode)
if __name__=='__main__': main()
