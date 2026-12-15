"""Replace only sizing.rs in the disposable test tree."""
import shutil
from pathlib import Path

def overlay(rust, abi, work):
    dst=work/"overlay"
    shutil.copytree(rust,dst,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    grid=dst/"layout/grid"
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
        assert text.count(old)==1
        file.write_text(text.replace(old,new))
    replace(grid/"Cargo.toml","[dependencies]",'[dependencies]\ngd-sizing = { path = "sizing_bindings" }')
    key='name = "exact-layout-grid"\nversion = "0.1.0"\ndependencies = ['
    replace(dst/"Cargo.lock",key,'name = "gd-sizing"\nversion = "0.0.1"\n\n[[package]]\n'+key+'\n "gd-sizing",')
    for crate in ("grid","block"):
        for path in (rust/"layout"/crate/"tests").rglob("*.rs"):
            assert path.read_bytes()==(dst/path.relative_to(rust)).read_bytes()
    return dst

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
