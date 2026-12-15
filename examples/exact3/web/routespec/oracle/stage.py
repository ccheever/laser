from pathlib import Path
import os,sys
root=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(root/'oracle'))
from join import assemble

def stage(dest):
    before=Path.cwd()
    os.chdir(root)
    try:
        log={}
        assemble(['sanitize','facts','routespec'],dest,log)
        return log
    finally:
        os.chdir(before)

if __name__=='__main__':stage(Path(sys.argv[1]).resolve())
