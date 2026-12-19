"""Record shared artifact identities and the imports Lean actually resolves."""
# @ref LLP 0049.017.011#checking-the-consumer-once
from pathlib import Path
import subprocess
import sys

core = Path(sys.argv[1]).resolve()
modules = (core / "order").read_text().split() + (core / "client").read_text().split()
expected = {core / (name + ".olean") for name in modules}
if len(expected) != len(modules) or set(core.glob("*.olean")) != expected:
    raise ValueError("unexpected shared modules")
if len(sys.argv) == 2:
    for artifact in sorted(expected):
        st = artifact.stat()
        print(artifact.name, st.st_dev, st.st_ino, st.st_mtime_ns, st.st_size)
else:
    # Every import must be the standard prelude, an earlier local module
    # or a shared artifact. A provider cannot shadow a shared module.
    prelude = Path(subprocess.check_output(["lean", "--print-libdir"], text=True).strip())
    here = Path.cwd()
    allowed = {prelude / "Init.olean"}
    if here != core:
        allowed.update(expected)
        if list(core.glob("*.lean")) or list(core.glob("*.quote")):
            raise ValueError("consumer sources still present")
    for name in sys.argv[2:]:
        artifact = here / (name + ".olean")
        if artifact in allowed or (here != core and (core / artifact.name) in expected):
            raise ValueError("shadowed module " + name)
        deps = subprocess.check_output(["lean", "--deps", name + ".lean"], text=True)
        files = {Path(line).resolve() for line in deps.splitlines()}
        if not files <= allowed:
            raise ValueError((name, files - allowed))
        print(name, *sorted(dep.stem for dep in files))
        allowed.add(artifact)
