"""Edit the dependency and compiler with timestamps held still. Run with python3 -B r/tests/edits.py."""
import os
import shutil
import subprocess as sp
import sys
import tempfile
from pathlib import Path

R = Path(__file__).resolve().parents[1]


def replace(path, text):
    stamp = path.stat()
    path.write_text(text)
    os.utime(path, ns=(stamp.st_atime_ns, stamp.st_mtime_ns))


def run(d):
    # Never touch the compiler or the cache that another test is using.
    tool = d / "r"
    tool.mkdir()
    session = d / "one/compile/session.py"
    session.parent.mkdir(parents=True)
    shutil.copy2(R.parent / "one/compile/session.py", session)
    for path in R.iterdir():
        if path.suffix in (".py", ".h", ".txt"):
            shutil.copy2(path, tool)
    source, other, obj = d / "app.lsrr", d / "part.lsrr", d / "app.o"
    source.write_text("use part\npub fn answer(n: u32) -> u32: return value(n)\n")
    definition = "fn value(n: u32) -> u32: return n +% 3\n"
    other.write_text(definition)
    env = dict(os.environ, LASER_CACHE=str(d / "cache"))
    with sp.Popen([sys.executable, "-B", session, source, "-o", obj],
                  env=env, stdin=sp.PIPE, stdout=sp.PIPE, stderr=sp.PIPE, text=True) as p:
        def request(expected=0):
            p.stdin.write("build\n")
            p.stdin.flush()
            answer = p.stdout.readline().strip()
            assert answer == f"done {expected}", answer
            return obj.read_bytes()

        try:
            assert p.stdout.readline() == "ready\n"
            first = request()
            assert first == request()
            replace(other, definition.replace("3\n", "6\n"))
            changed = request()
            assert changed != first
            # Compare the same product with an empty S cache in a fresh process.
            sp.run([sys.executable, "-B", tool / "laser.py", "build", source, "--parts", "-o", obj],
                   env=dict(env, LASER_CACHE=str(d / "fresh")), check=True)
            assert changed == obj.read_bytes()
            replace(other, definition.replace("3\n", "?\n"))
            assert request(2) == changed
            replace(other, definition)
            assert request() == first
            # The same edit with checked arithmetic breaks the declared machine promise.
            promised = definition.replace(": return", ":\n\tships no check\n\treturn")
            replace(other, promised)
            checked = request()
            replace(other, promised.replace("+%", "+ "))
            assert request(2) == checked
            replace(other, definition)
            assert request() == first
            compiler = tool / "laser.py"
            replace(compiler, compiler.read_text().replace("ordinary programs", "ordinary Programs"))
            p.stdin.write("build\n")
            p.stdin.flush()
            assert p.wait(timeout=10) == 2
            assert "compiler changed" in p.stderr.read() and obj.read_bytes() == first
        finally:
            p.stdin.close()
            if p.poll() is None:
                p.wait(timeout=10)
    ended = sp.run([sys.executable, "-B", session, source, "-o", obj],
                   input="build\nbuild\n", env=env, capture_output=True, text=True, timeout=30)
    assert ended.returncode == 0 and ended.stdout.splitlines() == ["ready", "done 0", "done 0"], ended
    checker = tool / "blocks/.lake/build/bin/blocks"
    checker.parent.mkdir(parents=True)
    checker.write_text("old")
    def fingerprint():
        return sp.check_output([sys.executable, "-B", "-c",
            "from kept import compiler_hash; print(compiler_hash().hex())"], env=env, cwd=tool)
    old = fingerprint()
    with sp.Popen([sys.executable, "-B", session, source, "-o", obj],
                  env=env, stdin=sp.PIPE, stdout=sp.PIPE, stderr=sp.PIPE, text=True) as p:
        assert p.stdout.readline() == "ready\n"
        p.stdin.write("build\n")
        p.stdin.flush()
        assert p.stdout.readline() == "done 0\n"
        replace(checker, "new")
        assert fingerprint() != old
        out, err = p.communicate("build\n", timeout=10)
        assert p.returncode == 2 and not out and "compiler changed" in err, (out, err)
    print("Dependency edit, clean comparison, rejection, recovery, compiler change and EOF passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        run(Path(folder))
