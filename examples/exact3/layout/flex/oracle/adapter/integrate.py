"""Use only the generated ABI outside the original safe Rust crate."""
from pathlib import Path
import shutil
from workspace import FLEX, HERE, OUT, RUST, mirror, run, suite


def binding(folder, target=None):
    folder.mkdir(exist_ok=True)
    obj = folder / "flex.o"
    args = ["--target=" + target, "-ffreestanding", "-DLASER_FREESTANDING"] if target else []
    run("clang", *args, "-O3", "-std=c11", "-ffp-contract=off", "-c", OUT / "flex.c", "-o", obj)
    run("llvm-ar", "rcs", folder / "libflex.a", obj)
    lib = folder / "libflex_k.rlib"
    flags = ["--target", target] if target else []
    run("rustc", "--edition=2021", "--crate-name=flex_k", "--crate-type=rlib", "-Copt-level=3",
        *flags, OUT / "flex.rs", f"-Lnative={folder}", "-lstatic=flex", "-o", lib, cwd=RUST)
    return f"-Ldependency={folder} --extern=flex_k={lib}"


def prepare():
    work = mirror("integrated")
    src = work / "layout/flex/src"
    shutil.copyfile(HERE / "oracle/adapter/alignment.rs", src / "alignment.rs")
    for folder in ["tests", "examples"]:
        for ref in (FLEX / folder).rglob("*"):
            if ref.is_file():
                assert (work / ref.relative_to(RUST)).read_bytes() == ref.read_bytes()
    host = run("rustc","-vV",cwd=RUST).stdout.split("host: ")[1].splitlines()[0]
    native = binding(OUT / "native")
    wasm = binding(OUT / "wasm", "wasm32-unknown-unknown")
    key = "CARGO_TARGET_" + host.upper().replace("-", "_") + "_RUSTFLAGS"
    return work, {key: native, "RUSTDOCFLAGS": native,
                  "CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS": wasm}


def integrated():
    work, env = prepare()
    return [suite(work, p, env=env) for p in ("exact-layout-flex", "exact-layout-block")]
