"""R12 at full size through the overlaid public API (F1, F2): child output on
both sides of K's 2^28-byte piece and the audited 1.5 GB; artifacts hashed
in pieces up to and past 4 GiB; and a failure message on the envelope's
stated limit."""
import json, os, shutil, subprocess
from .overlay import work, tree, tool, base

PIECE = 1 << 28
CASES = [["capture",str(n),s,r] for n,s,r in [
    (PIECE-16,"out","ok"),(PIECE+1,"out","ok"),(PIECE+1,"err","fail"),(PIECE+1,"out","fail"),
    (1_500_000_000,"out","ok")]] + [["file",str(n)] for n in (65536,(1<<28)-1,1<<28,(1<<28)+1,(1<<32)-1,1<<32,(1<<32)+1)] + [
    ["envelope",str(n)] for n in (4097,1073741823)]

def run():
    shutil.copyfile(base/"edges.rs",tool/"examples/diagnostic_edges.rs")
    env=dict(os.environ,DIAG_ROOT=str(work),DIAG_BINDINGS=str(work/"abi/diagnostics.rs"))
    cmd=["cargo","build","--release","--offline","--locked","-p","exact-apple-tool","--example","diagnostic_edges","--message-format=json"]
    r=subprocess.run(cmd,cwd=tree,env=env,capture_output=True,text=True)
    if r.returncode:
        raise RuntimeError(r.stdout[-3000:]+r.stderr[-900:])
    exe,=[v["executable"] for v in map(json.loads,r.stdout.splitlines()) if v.get("executable")]
    results=[]
    for case in CASES:
        c=subprocess.run([exe,*case],cwd=tree,env=env,capture_output=True,text=True)
        if c.returncode:
            raise RuntimeError(f"{case}: {c.stdout[-500:]} {c.stderr[-1500:]}")
        results.append(c.stdout.strip())
        print(results[-1],flush=True)
    return dict(command=" ".join(cmd),cases=results)
