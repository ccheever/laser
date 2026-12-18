"""Reorder entry points, record their positions and retain both timing passes."""
from pathlib import Path
import random
import sys

from build import LIBS, run

NAMES = ["_"+a+"_"+f for a in ("opal","jade","natural","tuned","expert")
         for f in ("extend","construct","query") if (a,f)!=("expert","query")]
NAMES.append("_ComputeCumulativeSumRow_NEON")
ORDERS = ("first","last")
PLACES = range(4)
def trials(h):
    return range(24 if h else 32)


def link(root):
    with (root/"positions.csv").open("x") as out:
        print("order,link,"+",".join(NAMES),file=out)
        for order in ORDERS:
            positions = {n:set() for n in NAMES}
            names = NAMES if order=="first" else list(reversed(NAMES))
            (root/"order").write_text("_pad\n"+"\n".join(names)+"\n")
            for i in PLACES:
                exe = order+str(i)
                (root/"pad.s").write_text(".text\n.globl _pad\n.no_dead_strip _pad\n_pad:\n.space %d\n" %
                                          (4*(1+4*i)))
                run(root,"clang","-Wl,-order_file,order","-Wl,-dead_strip","pad.s","time.o",*LIBS,"-o",exe)
                found = {}
                for line in run(root,"llvm-nm","-gU",exe).splitlines():
                    addr,kind,n = line.split()
                    if n in NAMES:
                        assert kind=="T" and n not in found
                        found[n]=int(addr,16)
                assert set(found)==set(names) and sorted(names,key=found.get)==names, found
                for n in NAMES:
                    positions[n].add(found[n]%64)
                print(order,i,*(hex(found[n]) for n in NAMES),sep=",",file=out)
            assert all(len(p)==4 for p in positions.values()), positions


def measure(root):
    rng = random.Random(133)
    with (root/"samples.csv").open("x") as out:
        print("order,link,trial,width,height,pass,arm,ns",file=out)
        order_ids = list(trials(0))
        rng.shuffle(order_ids)
        for trial in order_ids:
            jobs = [(o,p) for o in ORDERS for p in PLACES]
            rng.shuffle(jobs)
            for order,p in jobs:
                rows = run(root,root/(order+str(p)),str(trial)).splitlines()
                assert len(rows)==(84 if trial<24 else 48)
                for row in rows:
                    print(order,p,trial,row,sep=",",file=out)
            out.flush()


if __name__=="__main__":
    assert __debug__
    root = Path(sys.argv[1]).resolve()
    link(root)
    measure(root)
