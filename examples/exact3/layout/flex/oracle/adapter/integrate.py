"""Use only the generated ABI outside the original safe Rust crate."""
from pathlib import Path
import shutil
import hashlib
from workspace import FLEX, HERE, OUT, RUST, mirror, run, suite, snapshot


def binding(folder, target=None, source=OUT, name=''):
    folder.mkdir(exist_ok=True)
    snapshot([folder])
    obj = folder / "flex.o"
    args = ["--target=" + target, "-ffreestanding", "-DLASER_FREESTANDING"] if target else []
    run("clang", *args, "-O3", "-std=c11", "-ffp-contract=off", "-c", source / "flex.c", "-o", obj)
    run("llvm-ar", "rcs", folder / "libflex.a", obj)
    lib = folder / "libflex_k.rlib"
    from adapter.skip import harness
    rust = harness(name,source/"flex.rs",folder)
    flags = ["--target", target] if target else []
    run("rustc", "--edition=2021", "--crate-name=flex_k", "--crate-type=rlib", "-Copt-level=3",
        *flags, rust, f"-Lnative={folder}", "-lstatic=flex", "-o", lib, cwd=RUST)
    return f"-Ldependency={folder} --extern=flex_k={lib}"


def prepare(name="integrated", abi="geoabi"):
    work = mirror(name)
    src = work / "layout/flex/src"
    source = OUT
    if name.startswith("geo"):
        from geo import project, WIRE
        project(work)
        source = OUT / abi
        body = (HERE / "oracle/adapter/geometry.rs").read_text()
        (src / "geometry.rs").write_text(body + "\n" + WIRE.read_text())
    shutil.copyfile(HERE / "oracle/adapter/alignment.rs", src / "alignment.rs")
    dist = src / "distribution.rs"
    test = "#[cfg(test)]\nmod tests"
    body = (HERE / "oracle/adapter/distribution.rs").read_text()
    original = dist.read_text()
    tests = original[original.index(test):]
    dist.write_text(body + "\n" + tests)
    assert dist.read_text().endswith(tests)
    # Preserve the original pre-charge. Only propagate K's new refusal value.
    layout = src / "layout.rs"
    text = layout.read_text()
    call = "if rounds.step(targets) {"
    assert text.count(call) == 1
    layout.write_text(text.replace(call, """if match rounds.try_step(targets) {
        Ok(done) => done,
        Err(e) => finish_return!(FrameStep::Refuse(e)),
    } {"""))
    for folder in ["tests", "examples"]:
        for ref in (FLEX / folder).rglob("*"):
            if ref.is_file():
                assert (work / ref.relative_to(RUST)).read_bytes() == ref.read_bytes()
    host = run("rustc","-vV",cwd=RUST).stdout.split("host: ")[1].splitlines()[0]
    prefix = "" if name == "integrated" else name + "-"
    native = binding(OUT / (prefix + "native"), source=source, name=name)
    wasm = binding(OUT / (prefix + "wasm"), "wasm32-unknown-unknown", source=source)
    # Make the native binding part of the Cargo input even when the
    # --extern path is stable. Keep both test and benchmark arms fresh.
    stamp = hashlib.sha256((OUT / (prefix + "native") / "libflex_k.rlib").read_bytes()).hexdigest()
    with (src / "lib.rs").open("a") as stream:
        stream.write("\n// flex_k native library " + stamp + "\n")
    key = "CARGO_TARGET_" + host.upper().replace("-", "_") + "_RUSTFLAGS"
    return work, {key: native, "RUSTDOCFLAGS": native,
                  "CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS": wasm}


def integrated():
    work, env = prepare("geoint")
    return [suite(work, env=env), suite(work, release=False, env=env),
            suite(work, "exact-layout-block", env=env)]
