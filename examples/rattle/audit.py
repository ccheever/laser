"""Inspect the timed worker symbols, then run fresh sanitized C objects."""
from build import Path, run, sys, subprocess
import re
from suite import ARMS, walk


def inspect(w):
    names = subprocess.check_output(["xcrun","nm","-n",w/"bench"],text=True)
    [expert] = re.findall(r" t (\w+solvers6expert)$",names,re.M)
    for sym in ("_scheduled_solve","_forced_solve","_unrolled_solve","_worker",expert):
        text = subprocess.check_output(["llvm-objdump","--disassemble-symbols="+sym,w/"bench"],text=True)
        rows = re.findall(r"^[a-f0-9]+: [a-f0-9]{8}\s+([^\n]+)",text,re.M)
        if not rows:
            raise ValueError(sym)
        jumps = sum(bool(re.match(r"b[.\s]|cb|tb",row)) for row in rows)
        vectors = sum(bool(re.search(r"\.(16b|2d)\b",row.split()[0])) for row in rows)
        print(sym,len(rows),jumps,sum("[sp" in row for row in rows),vectors,flush=True)


def sanitize(w):
    # Use a separate binary and keep the original archives intact.
    clang = "/usr/bin/clang"
    san = "-fsanitize=address,undefined"
    runtime = subprocess.check_output([clang,"-print-resource-dir"],text=True).strip()+"/lib/darwin"
    objects = []
    for arm in [*ARMS,"delta","delta_forced","unrolled","worker"]:
        extra = []
        if arm=="guard":
            c = w/"guard.c"
            extra = ["-I",w/"exact/out","-Dlaser_run=guard_run","-Dlaser_solve=guard_solve"]
        elif arm=="worker":
            c = w/"worker.c"
        else:
            [c] = (w/arm/"out").glob("*.c")
        obj = "audit-"+arm+".o"
        run(clang,"-std=c11","-O2",san,"-fno-sanitize-recover=all",*extra,"-c",c,"-o",obj,cwd=w)
        objects.extend(["-C","link-arg="+obj])
    lib = Path((w/"libs").read_text())
    run(*walk.FLAGS,"-C","lto=fat","-L",f"dependency={lib.parent}","-L",".",
        "--extern",f"ibex_bc={lib}","--extern","control=libcontrol.rlib",
        "--cfg",'feature="control_c"',"--cfg",'feature="followup"',"--cfg",'feature="pcs"',
        "-C","linker="+clang,"-C","link-arg=-Wl,-rpath,"+runtime,
        "-C","link-arg="+runtime+"/libclang_rt.asan_osx_dynamic.dylib",*objects,"suite.rs","-o","audit",cwd=w)
    run(w/"audit","check",*sorted(w.glob("*.ibc")),cwd=w)


if __name__ == "__main__":
    work = Path(sys.argv[1]).resolve()
    inspect(work)
    sanitize(work)
