"""Compare the two normally ignored mixed-tree checks without treating a failure as a pass."""
import hashlib, os, re
from pathlib import Path

def mixed(run, rust, work):
    results=[]
    for tree,folder in [(rust,"reference-target"),(work/"overlay","integrated-target")]:
        log=run("cargo","test","--offline","--locked","-p","exact-layout-block",
                "--test","end_to_end_reuse_and_receipts","--","--ignored","--test-threads=1",
                reject=True,cwd=tree,env=dict(os.environ,CARGO_TARGET_DIR=str(work/folder)))
        assert "test bounded_runs_and_cancelled_restart ... ok" in log
        assert "test insertion_reuse_without_origin_and_incremental_equals_fresh ... FAILED" in log
        assert "failed: uncached seed 1" in log
        details=re.findall(r"^ *(?:left|right): CanonicalTree .*",log,re.M)
        assert len(details)==2
        results.append("\n".join(details)+"\n")
    assert results[0]==results[1]
    assert Path("oracle/uncached-seed-1.txt").read_bytes()==results[0].encode()
    return dict(passed_each=1,failed_each=1,failed="insertion_reuse_without_origin_and_incremental_equals_fresh",
                assertion="uncached seed 1",identical_tree_output=hashlib.sha256(results[0].encode()).hexdigest())
