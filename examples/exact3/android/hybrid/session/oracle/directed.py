"""Run the Wasm replay first, and retain the lead's full fallback."""
import hashlib
import subprocess

def install(g):
    full=g.review.directed
    def check(c,src,changes):
        cmd=[c.LASER,"build","fault.lsrk","--target=wasm32","--release","--lean",
             "--wasm-ld-arg=-zstack-size=524288","-o","cases.wasm"]
        runner=["node",c.ROOT/"oracle/group.js","session","all"]
        def trial(body):
            (g.work/"fault.lsrk").write_text(body)
            subprocess.run(cmd,cwd=g.work,check=True,stdout=subprocess.PIPE)
            return subprocess.run(runner,cwd=g.work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        assert trial(src).returncode==0
        refused=[]
        for i,(before,after) in enumerate(changes):
            assert src.count(before)==1,before
            result=trial(src.replace(before,after))
            if result.returncode and "AssertionError" in result.stdout:
                (g.work/f"directed_{i}.log").write_text(result.stdout)
                refused.append([before,after])
            else:
                refused.extend(full(c,src,[(before,after)]))
            print("refused",before,flush=True)
        c.LOG.extend(["$LASER build fault.lsrk --target=wasm32 --release --lean --wasm-ld-arg=-zstack-size=524288 -o cases.wasm",
                      "node $ROOT/oracle/group.js session all for each directed edit"])
        check.hashes={"cases":hashlib.sha256(src.encode()).hexdigest(),
                      "driver":hashlib.sha256((c.ROOT/"oracle/group.js").read_bytes()).hexdigest(),
                      "edits":hashlib.sha256(repr(changes).encode()).hexdigest(),
                      "runner":hashlib.sha256((g.oracle/"directed.py").read_bytes()).hexdigest()}
        return refused
    g.review.directed=check
