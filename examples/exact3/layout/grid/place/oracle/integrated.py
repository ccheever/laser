import os
from integration import overlay
import re

def integration(run,rust,abi,work,files):
    dst=overlay(rust,abi,work,files)
    os.environ["GD_PLACE_RUN"]=work.name
    info={"bypassed":["layout/grid/src/"+f for f in files]}
    for crate in ["exact-layout-grid","exact-layout-block"]:
        extra=["--","--test-threads=2"]
        if crate=="exact-layout-grid":
            extra.append("--include-ignored")
        log=run("cargo","test","--target-dir",work.parent/"place-integrated","--offline","--locked","-p",crate,*extra,cwd=dst)
        (work/(crate+".log")).write_text(log)
        cases=re.findall(r"test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored",log)
        passed,failed,ignored=map(sum,zip(*(map(int,x) for x in cases)))
        assert passed and not failed
        if crate=="exact-layout-block":
            assert "named_grid_lines::editing_a_named_placement_matches_fresh_and_numeric_placement ... ok" in log
        else:
            assert not ignored and "repeated_lines::repeated_names_follow_the_count_before_collapse ... ok" in log
        info[crate]=dict(passed=passed,failed=failed,ignored=ignored)
        print(crate,info[crate],flush=True)
    return info
