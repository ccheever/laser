"""Use the joined Wasm cases to reject directed edits before native replay."""
from pathlib import Path
import runpy
import subprocess
import sys

parent = Path.cwd()/"oracle"
sys.path.insert(0,str(parent))
import review

native = review.directed


def directed(c, src, changes):
    def run(code):
        (c.WORK/"fault.lsrk").write_text(code)
        subprocess.run([c.LASER,"build","fault.lsrk","--target=wasm32","--release","--lean",
                        "--wasm-ld-arg=-zstack-size=524288","-o","cases.wasm"],
                       cwd=c.WORK,check=True,stdout=subprocess.DEVNULL)
        return subprocess.run(["node",parent/"group.js","jni","all"],cwd=c.WORK,
                              capture_output=True,text=True,timeout=15)

    run(src).check_returncode()
    rejected=[]
    for index,(before,after) in enumerate(changes):
        assert src.count(before)==1,before
        result=run(src.replace(before,after))
        (c.WORK/f"directed_{index}.log").write_text(result.stdout+result.stderr)
        if result.returncode and "AssertionError" in result.stderr:
            rejected.append([before,after])
            print("Wasm refused",before,flush=True)
        else:
            rejected.extend(native(c,src,[(before,after)]))
    # Keep the retained test module identical to the unmutated input.
    run(src).check_returncode()
    c.LOG.append("$LASER build fault.lsrk --target=wasm32 --release --lean --wasm-ld-arg=-zstack-size=524288 -o cases.wasm && node $ROOT/oracle/group.js jni all for each directed edit")
    return rejected


review.directed=directed
runpy.run_path(str(parent/"group.py"),run_name="__main__")
