"""Replace sizing.rs and lend it the K placement owner in a disposable tree."""
import shutil
import subprocess
import sys
from pathlib import Path

GRID=Path("..").resolve()

def lead(code, *args, cwd=GRID):
    # Run a published function from a sibling directory without editing it.
    return subprocess.run([sys.executable,"-c","import sys; sys.path.insert(0,'oracle'); "+code,*map(str,args)],
                          cwd=cwd,check=True,capture_output=True,text=True).stdout

def placement_libraries(run, laser, work, pin):
    # The place group builds its exported functions and its cells owner, which
    # already joins the coverage loan (shared/coverage.lsrk, shared/lookup.lsrk).
    # Both are rebuilt from the committed K on every run and used as published.
    import hashlib
    stage=work/"place_abi"
    stage.mkdir()
    run("./check.sh","build",cwd=GRID/"place",env_extra=dict(GRID_STAGE=str(stage),K_PIN=pin))
    assert "fn r#coverage(" in (stage/"cells.rs").read_text()
    return stage,{name:hashlib.sha256((stage/name).read_bytes()).hexdigest()
                  for name in ("cells.rs","libcells.a","place.rs","libplace.a")}

def overlay(rust, abi, work, place):
    dst=work/"overlay"
    # The place group's overlay installs its placement and repeat adapters and
    # applies the coverage migration to the frame and the stock sizing module
    # once. Sizing then replaces that module and touches nothing else.
    lead("from integration import overlay; from pathlib import Path; "
         "overlay(*map(Path,sys.argv[1:4]),['repeat.rs','placement.rs'])",rust,place,work,cwd=GRID/"place")
    assert dst.is_dir()
    grid=dst/"layout/grid"
    frame=(grid/"src/lib.rs").read_text()
    assert frame.count("placement.repeat_flags |= 4 << axis;")==1
    assert frame.count("let coverage = self.placement.as_ref().unwrap();")==1
    migrated=(grid/"src/sizing.rs").read_text()
    assert "coverage: &crate::placement::Placement," in migrated and "BTreeMap" not in migrated
    shutil.copyfile("oracle/adapter/sizing.rs",grid/"src/sizing.rs")
    native=grid/"sizing_bindings"
    native.mkdir()
    (native/"Cargo.toml").write_text('[package]\nname="gd-sizing"\nversion="0.0.1"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (native/"lib.rs").write_text('#![no_std]\n'+(abi/"sizing.rs").read_text())
    shutil.copyfile(abi/"libgd.a",native/"libgd.a")
    (native/"build.rs").write_text('''fn main() {
    println!("cargo:rerun-if-changed=libgd.a");
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=gd");
}
''')
    def replace(file,old,new):
        text=file.read_text()
        assert text.count(old)==1, old
        file.write_text(text.replace(old,new))
    # No coverage map remains in Rust: not in the frame, the placement adapter
    # or sizing.
    for name in ("lib","placement","sizing"):
        code=(grid/"src"/(name+".rs")).read_text()
        assert "coverage: [Option<BTreeMap" not in code and ".coverage[" not in code, name
    replace(grid/"Cargo.toml","[dependencies]",'[dependencies]\ngd-sizing = { path = "sizing_bindings" }')
    key='name = "exact-layout-grid"\nversion = "0.1.0"\ndependencies = ['
    replace(dst/"Cargo.lock",key,'name = "gd-sizing"\nversion = "0.0.1"\n\n[[package]]\n'+key+'\n "gd-sizing",')
    for crate in ("grid","block"):
        for path in (rust/"layout"/crate/"tests").rglob("*.rs"):
            assert path.read_bytes()==(dst/path.relative_to(rust)).read_bytes()
    return dst

def coverage_controls(run, dst):
    # R9 for the coverage loan: the grid suite must fail when the adapter
    # skips the placement owner's answer or replaces it.
    path=dst/"layout/grid/src/sizing.rs"
    code=path.read_text()
    call="coverage.covered_line(axis, line)"
    assert code.count(call)==1
    refused={}
    for name,replacement in [("skipped_lookup","{ let _ = coverage; None::<i64> }"),
                             ("replaced_answer","{ let _ = "+call+"; Some(1) }"),
                             ("other_line","coverage.covered_line(axis, line + 1)")]:
        path.write_text(code.replace(call,replacement))
        log=run("cargo","test","--offline","--locked","-p","exact-layout-grid","--","--include-ignored",cwd=dst,reject=True)
        failed=sorted(set(__import__("re").findall(r"(?m)^test (\S+) \.\.\. FAILED$",log)))
        assert failed, log[-2000:]
        refused[name]=failed
    path.write_text(code)
    return refused

def integrated(run, dst):
    import re
    info={"bypassed":["layout/grid/src/sizing.rs"]}
    for crate in ("exact-layout-grid","exact-layout-block"):
        extra=["--","--include-ignored"] if crate=="exact-layout-grid" else []
        log=run("cargo","test","--offline","--locked","-p",crate,*extra,cwd=dst)
        cases=re.findall(r"test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored",log)
        passed,failed,ignored=map(sum,zip(*(map(int,x) for x in cases)))
        assert passed and not failed
        if crate=="exact-layout-grid":
            assert not ignored and log.count("test fractional_tracks::")==2
        else:
            assert "test grid_ratio_column_review_bounds_the_work_of_each_turn ... ok" in log
        info[crate]=dict(passed=passed,failed=failed,ignored=ignored)
        print(crate,info[crate],flush=True)
    return info

def extra_tests(run, rust, dst):
    import hashlib
    outputs=[]
    for tree in (rust,dst):
        log=run("cargo","test","--offline","--locked","-p","exact-layout-block",
                "--test","end_to_end_reuse_and_receipts","--","--ignored",cwd=tree,reject=True)
        assert "test bounded_runs_and_cancelled_restart ... ok" in log
        assert "test insertion_reuse_without_origin_and_incremental_equals_fresh ... FAILED" in log
        assert "assertion `left == right` failed: uncached seed 1" in log
        failure="".join(line for line in log.splitlines(True) if "CanonicalTree {" in line)
        assert failure.count("CanonicalTree {")==2
        outputs.append(failure)
    assert outputs[0]==outputs[1]
    return dict(passed="bounded_runs_and_cancelled_restart",
                failed_both="insertion_reuse_without_origin_and_incremental_equals_fresh",
                output="assertion `left == right` failed: uncached seed 1",
                identical_trees_sha256=hashlib.sha256(outputs[0].encode()).hexdigest())
