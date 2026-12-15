"""Link the generated libraries into one disposable workspace."""
import os, re, shutil
from pathlib import Path
from instrument import expose

def install(rust,work,abi):
    dst=work/"overlay"
    if not dst.exists():
        shutil.copytree(rust,dst,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
        expose(dst)
    grid=dst/"layout/grid"
    ref=rust/"layout/grid/src/tracks.rs"
    assert "#[test]" not in ref.read_text()
    adapter="\n".join(Path("oracle",p).read_text() for p in ("format.rs","adapter/tracks.rs"))
    (grid/"src/tracks.rs").write_text(adapter)
    for crate in ("layout/grid","layout/block"):
        for test in (rust/crate/"tests").rglob("*.rs"):
            assert test.read_bytes()==(dst/test.relative_to(rust)).read_bytes()
    native=grid/"gd_tracks"
    native.mkdir(exist_ok=True)
    (native/"Cargo.toml").write_text('[package]\nname="gd-tracks"\nversion="0.0.1"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (native/"lib.rs").write_text('#![no_std]\ninclude!("tracks.rs");\npub mod session;\n')
    for f in ("tracks.rs","session.rs","libtracks.a","libsession.a"):
        shutil.copyfile(abi/f,native/f)
    (native/"build.rs").write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    for name in ["tracks","session"] {
        println!("cargo:rerun-if-changed=lib{name}.a");
        println!("cargo:rustc-link-lib=static={name}");
    }
}
''')
    def replace(name,key,value):
        text=(rust/name).read_text()
        assert text.count(key)==1
        (dst/name).write_text(text.replace(key,value))
    replace("layout/grid/Cargo.toml","[dependencies]",'[dependencies]\ngd-tracks = { path = "gd_tracks" }')
    key='name = "exact-layout-grid"\nversion = "0.1.0"\ndependencies = ['
    replace("Cargo.lock",key,'name = "gd-tracks"\nversion = "0.0.1"\n\n[[package]]\n'+key+'\n "gd-tracks",')
    return dst

def integrate(run,rust,work,abi):
    dst=install(rust,work,abi)
    results={"bypassed":["layout/grid/src/tracks.rs"]}
    for crate in ("exact-layout-grid","exact-layout-block"):
        extra=["--","--include-ignored"] if crate=="exact-layout-grid" else []
        log=run("cargo","test","--offline","--locked","-p",crate,*extra,cwd=dst,
                env=dict(os.environ,CARGO_TARGET_DIR=str(work/"integrated-target")))
        (work/(crate+".log")).write_text(log)
        cases=re.findall(r"test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored",log)
        passed,failed,ignored=map(sum,zip(*(map(int,x) for x in cases)))
        assert passed and not failed and "Compiling gd-tracks" in (work/"exact-layout-grid.log").read_text()
        if crate=="exact-layout-grid":
            assert not ignored and "fractional_tracks_keep_the_carry_in_track_order ... ok" in log
        else:
            assert "named_grid_lines::editing_a_named_placement_matches_fresh_and_numeric_placement ... ok" in log
        results[crate]=dict(passed=passed,failed=failed,ignored=ignored)
        print(crate,results[crate],flush=True)
    return results
