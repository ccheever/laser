"""Replay the copied K program against all committed cases with the pinned Pilot."""
import os
from pathlib import Path
import subprocess as sp
import sys
import tempfile

from audit import joined, helper_source

work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "fs-sweep"
pilot = work / "pilot"


def prepare():
    # Build unchanged upstream libraries outside both source trees.
    work.mkdir(parents=True, exist_ok=True)
    root = Path(os.environ["LASER"]).resolve().parent
    root = Path(sp.check_output(["git", "-C", root, "rev-parse", "--show-toplevel"], text=True).strip())
    pin = sp.check_output(["git", "-C", root, "rev-parse", "HEAD"], text=True).strip()
    src = work / pin
    src.mkdir(exist_ok=True)
    archive = sp.check_output(["git", "-C", root, "archive", pin, "Cargo.toml", "Cargo.lock", "crates"])
    sp.run(["tar", "-x", "-C", src], input=archive, check=True)
    build = work / "build"
    libs = ["laser-ir", "laser-pilot", "laser-syntax"]
    sp.run(["cargo", "build", "--release", "--offline", "--locked", "--target-dir", build,
            *[f"--package={lib}" for lib in libs]], cwd=src, check=True)
    out = build / "release"
    sp.run(["rustc", "-O", "--edition=2021", "oracle/pilot.rs", "-Ldependency="+str(out),
            *["--extern="+name+"="+str(out/("lib"+name+".rlib")) for name in
              [lib.replace("-", "_") for lib in libs]], "-o", pilot], check=True)
    print("Pilot", pin, flush=True)


def test():
    vectors = "".join(Path("oracle", f+".txt").read_text()
                      for f in ["vectors", "operations", "seeded", "private"])
    helpers = helper_source()
    program = joined()+"\n"+helpers.expandtabs(2)+"\n"+vectors.expandtabs(2)
    result = sp.run([pilot], text=True, input=program, capture_output=True)
    if result.returncode:
        print(result.stderr, file=sys.stderr)
        if result.returncode != 1:
            with tempfile.NamedTemporaryFile(dir=work, prefix="error-", delete=False, mode="w") as log:
                log.write(result.stderr)
        sys.exit(1)
    assert int(result.stdout) == program.count("pub fn test_efs_")
    print("Pilot tests", result.stdout.strip())


if __name__ == "__main__":
    if sys.argv[1:] == ["prepare"]:
        prepare()
    test()
