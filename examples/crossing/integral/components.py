"""Secondary diagnostic only. One link, grouped Rust in natural's slot."""
import csv
from pathlib import Path
from statistics import median
import sys
from build import CC, HERE, LIBS, run

def build(root):
    # Keep all original validation and initialization. Only the scan differs.
    source = (HERE/"rust/area.rs").read_text()
    begin = source.index("#[inline]\nfn scan(")
    end = source.index("#[unsafe(no_mangle)]",begin)
    (root/"grouped.rs").write_text(source[:begin]+(HERE/"grouped.rs").read_text()+source[end:])
    run(root,"rustc","--edition=2024","--crate-type=lib","--emit=obj","-Copt-level=3",
        "-Ctarget-cpu=native","-Cpanic=abort","grouped.rs","-o","grouped.o")
    libs = ["grouped.o" if a=="rust.o" else a for a in LIBS]
    for name,src in (("verify","check.c"),("parts","time.c")):
        run(root,*CC,"-DPHASES",HERE/src,*libs,"-Wl,-dead_strip","-o",name)
    print(run(root,root/"verify").replace("natural","grouped"),end="")


def measure(root):
    with (root/"parts.csv").open("x") as f:
        print("phase,trial,width,height,pass,arm,ns",file=f)
        for i in range(32):
            for mode in ((1,2) if i%2==0 else (2,1)):
                if mode==2 and i>=24:
                    continue
                rows = run(root,root/"parts",str(i),str(mode)).splitlines()
                assert len(rows)==(48 if i>=24 else 84 if mode==1 else 36)
                for row in rows:
                    print(mode,i,row.replace("natural","grouped"),sep=",",file=f)


def report(path):
    rows = {}
    with path.open() as f:
        for r in csv.DictReader(f):
            key = tuple(int(r[k]) for k in ("phase","height","width","trial","pass"))+(r["arm"],)
            assert key not in rows and float(r["ns"])>0
            rows[key]=float(r["ns"])
    assert len(rows)==120*24+48*8
    for phase,h,w in sorted({k[:3] for k in rows}):
        def samples(arm):
            return [(rows[phase,h,w,i,0,arm]+rows[phase,h,w,i,1,arm])/2 for i in range(24 if h else 32)]
        print("row" if not h else "build" if phase==1 else "query64",w,
              *(arm+"=%.2f"%median(samples(arm)) for arm in ("opal","jade","grouped","tuned","expert")))


if __name__=="__main__":
    assert __debug__
    if len(sys.argv)==1:
        report(HERE/"parts.csv")
    else:
        root = Path(sys.argv[1]).resolve()
        build(root)
        measure(root)
        report(root/"parts.csv")
