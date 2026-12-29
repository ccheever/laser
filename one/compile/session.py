"""Research only. Local edit session for one native object. One 'build' line per request, EOF to quit."""
import argparse
import hashlib
import os
import shutil
import sys
from pathlib import Path

R = Path(__file__).resolve().parents[2] / "r"


def identity():
    """The parent holds imported code only. Detect a changed compiler before forking."""
    modules = [(p.name, hashlib.sha256(p.read_bytes()).digest())
               for p in sorted(R.iterdir()) if p.suffix in (".py", ".h") or p.name == "c_names.txt"]
    from judge import TOOL
    tools = []
    for name in (sys.executable, "clang"):
        path = shutil.which(name)
        if path:
            info = os.stat(path)
            tools.append((path, info.st_dev, info.st_ino, info.st_size, info.st_ctime_ns))
    if TOOL.exists():
        tools.append((TOOL, hashlib.sha256(TOOL.read_bytes()).digest()))
    return modules, tools


def main():
    # @ref LLP 0068.031.000#trial — fork before any cache locks, input, temporary directories or worker threads.
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("file", type=Path)
    parser.add_argument("-o", type=Path, required=True)
    args = parser.parse_args()
    if not hasattr(os, "fork") or args.file.suffix != ".lsrr" or args.o.suffix != ".o":
        parser.error("edit requires fork, one .lsrr input and one native .o output")
    # Ignore timestamp-based .pyc files, including ones left here by other commands.
    sys.dont_write_bytecode, sys.pycache_prefix = True, os.devnull
    sys.path.insert(0, str(R))
    initial = identity()
    import laser
    import held
    import kept
    import leads
    import promised
    sys.argv = [laser.__file__, "build", str(args.file.absolute()), "--parts", "-o", str(args.o.absolute())]
    print("ready", flush=True)
    for line in sys.stdin:
        if line.strip() != "build":
            parser.error("send build on its own line or close the input")
        if initial != identity():
            parser.error("the compiler changed, restart the session")
        sys.stderr.flush()
        pid = os.fork()
        if pid == 0:
            # Preserve normal atexit cleanup. Only the parent reads further requests.
            sys.stdout = sys.stderr
            return laser.main()
        _, status = os.waitpid(pid, 0)
        if initial != identity():
            parser.error("the compiler changed during the build, discard the output and restart the session")
        result = os.waitstatus_to_exitcode(status)
        print(f"done {result if result >= 0 else 2}", flush=True)


if __name__ == "__main__":
    sys.exit(main())
