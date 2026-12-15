from pathlib import Path
import sys,os,subprocess,shutil,json
from replay import replay

def joined():
    return 'from "types.lsrk" import AppleGesture, AppleRequest, AppleCompletion, AppleProgress, AppleReorderRow\n'+"\n".join(Path(f).read_text() for f in Path("join").read_text().splitlines())

def test(src):
    src.write_text(joined()+replay(Path('oracle/vectors.txt').read_text()))
    return src

if __name__=='__main__':
    d=Path(os.environ["TMPDIR"])
    src=test(d/"traces.lsrk")
    result=subprocess.run([os.environ["LASER"],"test",src,"--json"],text=True,stdout=subprocess.PIPE)
    print(result.stdout[:1400],flush=True)
    sys.exit(result.returncode)
