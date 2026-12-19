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
    # @ref LLP 0049.017.011#reusing-a-loop-before-linking
    # The loop sources are absent. Only the audited objects compiled
    # for these schedules may supply their module names in this link.
    names = sys.argv[2:]
    # @ref LLP 0049.017.011#restoring-room-after-a-pop
    if names[0] in ("--loops", "--replace-writers"):
        replace = names[0] == "--replace-writers"
        loops = Path(names[1]).resolve()
        names = names[2:]
        for name in (loops / "order").read_text().split():
            if replace and name in ("ElmLoop", "FirLoop"):
                if name not in names:
                    raise ValueError("missing replacement " + name)
                continue
            obj = here / (name+".olean")
            if (core / obj.name).exists() or (here / (name+".lean")).exists():
                raise ValueError("shadowed loop module " + name)
            if not obj.samefile(loops / obj.name):
                raise ValueError("different loop artifact " + name)
            print(name, "compiled", obj.stat().st_ino)
            allowed.add(obj)
    for name in names:
        artifact = here / (name + ".olean")
        if artifact in allowed or (here != core and (core / artifact.name) in expected):
            raise ValueError("shadowed module " + name)
        deps = subprocess.check_output(["lean", "--deps", name + ".lean"], text=True)
        files = {Path(line).resolve() for line in deps.splitlines()}
        if not files <= allowed:
            raise ValueError((name, files - allowed))
        print(name, *sorted(dep.stem for dep in files))
        allowed.add(artifact)
