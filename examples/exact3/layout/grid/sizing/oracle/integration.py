"""Replace sizing.rs and lend it the K placement owner in a disposable tree."""
import json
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
    # The place group stages its exported functions and cells owner. The lead's
    # assembly adds the coverage loan (shared/coverage.lsrk, shared/lookup.lsrk)
    # to that owner. Both are rebuilt from the committed K on every run.
    stage=work/"place_abi"
    stage.mkdir()
    run("./check.sh","build",cwd=GRID/"place",env_extra=dict(GRID_STAGE=str(stage),K_PIN=pin))
    # The generated binding is named after the source file.
    (work/"covered").mkdir()
    src=work/"covered"/"cells.lsrk"
    src.write_text(lead("import seams; sys.stdout.write(seams.covered_cells())"))
    report=json.loads(run(laser,"build",src,"--owner","GdPlacementCells","--release","--lean",
                          "--emit-abi",stage,"--static-lib",stage/"libcells.a","--json"))
    assert report["owner"]=="GdPlacementCells" and report["verification_mode"]=="lean4"
    assert "fn r#coverage(" in (stage/"cells.rs").read_text()
    sites=report["lean_ir"]
    return stage,dict(approved=sites["approved"],residual=sites["total"]-sites["approved"])

SEAM_FLAGS='''        placement.coverage = core::array::from_fn(|axis| {
            style.grid_container.auto_repeat[axis]
                .as_ref()
                .filter(|r| r.fit)
                .map(|_| BTreeMap::new())
        });
'''
SEAM_READ="let coverage = self.placement.as_ref().unwrap().coverage[axis].as_ref();"

def overlay(rust, abi, work, place):
    dst=work/"overlay"
    lead("from integration import overlay; from pathlib import Path; "
         "overlay(*map(Path,sys.argv[1:4]),['repeat.rs','placement.rs'])",rust,place,work,cwd=GRID/"place")
    assert dst.is_dir()
    grid=dst/"layout/grid"
    lead("import seams; from pathlib import Path; p=Path(sys.argv[1]); p.write_text(seams.placement(p.read_text()))",
         grid/"src/placement.rs")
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
    # The frame records which axes collapse auto-fit tracks and lends the
    # placement owner to sizing. No coverage map remains in Rust.
    replace(grid/"src/lib.rs",SEAM_FLAGS,'''        placement.repeat_flags = (0..2)
            .filter(|&axis| style.grid_container.auto_repeat[axis].as_ref().is_some_and(|r| r.fit))
            .fold(0, |flags, axis| flags | 4 << axis);
''')
    replace(grid/"src/lib.rs",SEAM_READ,"let coverage = self.placement.as_ref().unwrap();")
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
