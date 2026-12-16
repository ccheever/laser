from pathlib import Path
import sys,os,subprocess,shutil,json
from replay import replay

shared={"queues":"gesture_loans","reorder":"visit_rows","hooks":"hooks"}
def module(name):
    base=Path("shared") if Path("shared").is_dir() else Path("../shared")
    return (base/(name+".lsrk")).read_text()

def joined(portable=None):
    # The owner driver only accepts declaration-only siblings. Give it
    # one entry with the published bodies in dependency order. The
    # portable tests use the original sibling modules, byte for byte.
    header='from "types.lsrk" import AppleGesture, AppleRequest, AppleCompletion, AppleProgress, AppleReorderRow, AppleSpan\n'
    if portable is None:
        header+="\n".join(module(n).split("\n",1)[1] for n in shared)+"\n"
    else:
        for n,f in shared.items():
            (portable/(f+".lsrk")).write_text(module(n))
        header+=Path("imports").read_text()
    return header+"\n".join(Path(f).read_text() for f in Path("join").read_text().splitlines())

def test(src):
    src.write_text(joined(src.parent)+replay(Path('oracle/vectors.txt').read_text()))
    return src

if __name__=='__main__':
    d=Path(os.environ["TMPDIR"])
    src=test(d/"traces.lsrk")
    result=subprocess.run([os.environ["LASER"],"test",src,"--json"],text=True,stdout=subprocess.PIPE)
    print(result.stdout[:1400],flush=True)
    sys.exit(result.returncode)
