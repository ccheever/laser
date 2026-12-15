"""Relink the four reviewed K mutations with the same Rust boundary tests."""
from pathlib import Path
import json, os, subprocess as sp, sys, tempfile
import build, contacts, native, workspace

FAULTS = [
    ("M1", "1+(as_u64(999999999)/hz)", "as_u64(1000000000)/hz", "cap_rounds_up"),
    ("M4", "grade>s[j+9]", "grade>=s[j+9]", "duplicate_early_answer"),
    ("M5", "runs[2*mid]<=id", "runs[2*mid]<id", "surface_run_boundaries"),
    ("M6", "if n>=128: return 3", "if n>=127: return 3", "last_window_slot"),
]

def run(abi):
    work=Path(tempfile.mkdtemp(prefix="review-",dir=abi))
    print(work,flush=True)
    (work/"abi").symlink_to(abi/"abi")
    src=build.api()
    assert (abi/"api.lsrk").read_text()==src
    game=workspace.prepare(work)
    workspace.review(game,"adapter")
    cargo=sp.check_output(["cargo","build","--offline","--locked","--message-format=json",
                           "-p","exact-game-mount"],cwd=workspace.stock(work),text=True)
    base=contacts.dependencies(native.artifact_flags(cargo))
    results={}
    for label,old,new,test in [("baseline","","",""),*FAULTS]:
        d=work/label
        d.mkdir()
        if old:
            assert src.count(old)==1
            (d/"api.lsrk").write_text(src.replace(old,new))
            sp.run([os.environ["LASER"],"build","api.lsrk","--release","--lean",
                    "--static-lib","libmount.a"],cwd=d,check=True,stdout=sp.PIPE)
        else:
            (d/"libmount.a").symlink_to(abi/"libmount.a")
        sp.run(["rustc","--edition=2021","--test",game/"mount/src/lib.rs","-o",d/"review",
                *base,"-Lnative="+str(d),"-lstatic=mount"],check=True)
        p=sp.run([d/"review","ledger::review::","--test-threads=1"],stdout=sp.PIPE,text=True)
        (d/"log").write_text(p.stdout)
        failed=[line for line in p.stdout.splitlines() if line.endswith(" ... FAILED")]
        passed=[line for line in p.stdout.splitlines() if line.endswith(" ... ok")]
        assert len(passed)+len(failed)==len(FAULTS),p.stdout
        if old:
            assert p.returncode==101 and failed==[f"test ledger::review::{test} ... FAILED"],p.stdout
            results[label]=test
        else:
            p.check_returncode()
        print(label,len(passed),"passed",failed,flush=True)
    (work/"results.json").write_text(json.dumps(results,indent=2)+"\n")

if __name__=="__main__":
    run(Path(sys.argv[1]).resolve())
