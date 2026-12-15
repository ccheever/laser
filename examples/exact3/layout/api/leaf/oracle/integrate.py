import os
import re
import shutil
import sys
from pathlib import Path
from workspace import mirror, method, RUST, OUT as ROOT
from run import run
from witness import instrument, witnessed, SkippedK, ENTRIES, OPS
HERE=Path(__file__).resolve().parent
OUT=ROOT.parent/"leaf"

def scratch(name):
    work=mirror(name)
    src=work/"layout/api/src"
    # Private bit access for the ABI only. Leave the math untouched.
    with (src/"ratio.rs").open("a") as f:
        f.write("\nimpl AspectRatio {pub(crate) fn leaf_wire_bits(self)->[u64;2]{[self.width.to_bits() as u64,self.height.to_bits() as u64]}}\n")
    for folder in ["api/tests","api/examples","flex/tests"]:
        for ref in (RUST/"layout"/folder).rglob("*.rs"):
            assert (work/ref.relative_to(RUST)).read_bytes()==ref.read_bytes()
    return work,src/"leaf.rs"

def prepare():
    work,path=scratch("leaf_integrated")
    text=path.read_text()
    header=text[:text.index("fn ratio_components")].replace("const ZERO: U = U::ZERO;","")
    header=method(header,"natural_block_is_final",body="leaf_k::la_leaf_default_final().unwrap()")
    header=method(header,"is_replaced",body="leaf_k::la_leaf_replaced_tag(sizing(self)[0] as u32).unwrap()")
    header=method(header,"fixed",body="decode(&call(&[2,0,0,0,raw(size[0]),raw(size[1])])).unwrap()")
    header=method(header,"valid",body="metric_call(3,*self,known)[0]!=0")
    header+=text[text.index("type Source"):text.index("#[derive(Default)]\nstruct MeasuredLeaves")]
    path.write_text(header+"\n".join((HERE/p).read_text() for p in ["codec.rs","adapter/table.rs","adapter/bridge.rs"]))
    clang = os.environ.get("CLANG", "clang")
    ar = os.environ.get("LLVM_AR") or shutil.which("llvm-ar") or "ar"
    host = next(line.split()[1] for line in run("rustc", "-vV", cwd=RUST, capture=True).splitlines()
                if line.startswith("host:"))
    host_flags = "CARGO_TARGET_" + host.upper().replace("-", "_") + "_RUSTFLAGS"
    run(clang,"-c","-std=c11","-O3","-ffp-contract=off","-ffunction-sections",instrument(OUT),"-o",OUT/"sections.o")
    run(ar,"rcs",OUT/"libsections.a",OUT/"sections.o")
    lib=OUT/"libleaf_k.rlib"
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name=leaf_k","-Copt-level=3",
        OUT/"leaf.rs",f"-Lnative={OUT}","-lstatic=sections","-o",lib,cwd=RUST)
    flags=f"-Ldependency={OUT} --extern=leaf_k={lib}"
    wasm=OUT/"wasm"
    wasm.mkdir(exist_ok=True)
    target="wasm32-unknown-unknown"
    run(clang,"--target="+target,"-ffreestanding","-DLASER_FREESTANDING","-ffunction-sections",
        "-ffp-contract=off","-std=c11","-O3","-c",OUT/"leaf.c","-o",wasm/"sections.o")
    run(ar,"rcs",wasm/"libsections.a",wasm/"sections.o")
    wlib=wasm/"libleaf_k.rlib"
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name=leaf_k","-Copt-level=3",
        "--target",target,OUT/"leaf.rs",f"-Lnative={wasm}","-lstatic=sections","-o",wlib,cwd=RUST)
    return work,{host_flags:flags,"RUSTDOCFLAGS":flags,
                 "CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS":f"-Ldependency={wasm} --extern=leaf_k={wlib}"}

def integrated():
    work,env=prepare()
    if sys.platform == "darwin":
        # paid_by_use asks nm for GNU-style --defined-only and --demangle.
        nm = shutil.which(os.environ.get("LLVM_NM", "llvm-nm"))
        if nm:
            tools = OUT / "bin"
            tools.mkdir(exist_ok=True)
            link = tools / "nm"
            link.unlink(missing_ok=True)
            link.symlink_to(nm)
            env["PATH"] = str(tools) + os.pathsep + os.environ["PATH"]
    results = [witnessed(OUT,work,p,"--","--include-ignored",env=env) for p in ("exact-layout","exact-layout-flex")]
    with (work / "layout/api/src/leaf.rs").open("a") as out:
        out.write("\n" + (HERE / "refusals.rs").read_text())
    env["CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS"] = "true"
    bounds = witnessed(OUT, work, "exact-layout", "--lib", "leaf_boundaries::", env=env, label="boundaries")
    expected = re.findall(r"#\[test\]", (HERE/"refusals.rs").read_text())
    assert bounds["passed"] == len(expected) and not bounds["ignored"]
    # Flex reaches style admission. The API and boundary suites must also
    # exercise the solver and all the adapter's other entry points.
    assert "la_leaf_replaced_tag" in results[1]["k_entries"]
    assert {"frame", "measure", "post"} <= set(results[0]["k_calls"])
    assert "cache" in bounds["k_calls"]
    visits = results + [bounds]
    entries = set().union(*(s["k_entries"] for s in visits))
    calls = set().union(*(s["k_calls"] for s in visits))
    assert entries == set(ENTRIES), set(ENTRIES) - entries
    assert calls == set(OPS.values()), set(OPS.values()) - calls
    # Seed the audit bypass in the disposable workspace. The original Rust
    # should still pass its own tests and fail only the K execution check.
    path = work / "layout/api/src/leaf.rs"
    adapter = path.read_bytes()
    try:
        path.write_bytes((RUST / "layout/api/src/leaf.rs").read_bytes())
        del env["CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS"]
        witnessed(OUT, work, "exact-layout", "--test", "leaf", env=env, label="rust-only")
    except SkippedK as error:
        print("Rejected Rust-only adapter:", error, flush=True)
        bypass = dict(rejected=True, reason=str(error), control=error.result)
    else:
        raise AssertionError("Rust-only adapter passed the K execution check")
    finally:
        path.write_bytes(adapter)
    return dict(suites=visits, adapter="oracle/integrate.py", bypass=bypass)
