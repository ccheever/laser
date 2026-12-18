"""Exercise lexical recovery, including errors the K type system cannot detect."""
from dataclasses import dataclass, replace
from pathlib import Path
import os
import subprocess
import sys

HERE = Path(__file__).resolve().parent


@dataclass(frozen=True)
class Loan:
    owner: int
    generation: int
    start: int
    stop: int


def restore(left, right, changed, live):
    # Independent specification of one split. No runtime tag in the K client.
    if not (live and (left,right) == (Loan(7,9,0,3), Loan(7,9,3,6))):
        return None
    if not (0 <= changed <= left.stop):
        return None
    return False, range(changed, right.stop)


def check_model():
    l, r = Loan(7,9,0,3), Loan(7,9,3,6)
    done, survives = restore(l,r,2,True)
    assert 0 not in survives and list(survives)==[2,3,4,5]
    assert restore(l,r,2,done) is None
    assert restore(r,l,2,True) is None
    for bad in (replace(r,start=2),replace(r,owner=8),replace(r,generation=10)):
        assert restore(l,bad,2,True) is None


def trial(root):
    check_model()
    normal = (HERE/"partial.lsrk").read_text()
    for name in ["partial", "lie"]:
        d = root/name
        d.mkdir()
        code = normal if name=="partial" else normal.replace("return i\n","return 0\n")
        assert (code==normal)==(name=="partial")
        (d/"partial.lsrk").write_text(code)
        text = subprocess.check_output([os.environ["LASER"],"build","partial.lsrk","--release",
            "--lean","--emit-abi",".","--static-lib","./lib.a"],cwd=d,text=True)
        print(name,next(line.strip() for line in text.splitlines() if "CheckIr" in line))
        subprocess.run(["clang","-std=c11","-O3","-I.",HERE/"partial.c","lib.a","-o","run"],
                       cwd=d,check=True)
        assert subprocess.run(["./run"],cwd=d).returncode == (0 if name=="partial" else 3)
    overlap = """fn both(edit a:Slice[u64],edit b:Slice[u64])->u32:
  return a.len

pub fn wrong(edit data:Slice[u64],k:u32)->u32:
  return both(edit a:data.take_mut(k),edit b:data.take_mut(k))
"""
    (root/"bad.lsrk").write_text(overlap)
    p = subprocess.run([os.environ["LASER"],"check","bad.lsrk"],cwd=root,capture_output=True,text=True)
    assert p.returncode and "LSR1003" in p.stdout+p.stderr, p.stdout+p.stderr
    print("K refused overlapping edit. Oracle refused false count.")


if __name__=="__main__":
    if not __debug__:
        raise SystemExit("run with assertions")
    trial(Path(sys.argv[1]).resolve())
