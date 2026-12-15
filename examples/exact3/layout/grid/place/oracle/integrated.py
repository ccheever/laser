from integration import overlay
import re

def integration(run,rust,abi,work,files):
    dst=overlay(rust,abi,work,files)
    info={"bypassed":["layout/grid/src/"+f for f in files]}
    info["partial"]={"layout/grid/src/placement.rs":["extent_after","placement","positioned_lines","Occupancy","Candidate.advance","Placement.probe","Placement.mark"]}
    for crate in ["exact-layout-grid","exact-layout-block"]:
        extra=["--","--test-threads=2"]
        if crate=="exact-layout-grid":
            extra.append("--include-ignored")
        log=run("cargo","test","--offline","--locked","--target-dir",work/"integrated","-p",crate,*extra,cwd=dst)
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
