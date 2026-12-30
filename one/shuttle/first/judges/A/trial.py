"""python3 trial.py show|verify HAND-IN [ID ...] [--from FILE]

show:   makes a fresh copy of the hand-in with the change, builds it with its own build.sh, and runs the input on it (witness.c).
verify: makes another fresh copy with the change, with nothing in it but what was handed in, and runs verify.sh. One after the other.
What is found goes to results/HAND-IN-ID.json, and all output beside it."""
import difflib
import importlib.util
import json
import os
import pathlib
import shutil
import subprocess
import sys
import time

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE / "results"
CLEAN = {k: v for k, v in os.environ.items() if not k.startswith("LASER")}


def load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m.changes


def copy(which, id_, edits, what):
    """The hand-in as it was handed in, with this change. Nothing from any run is in there."""
    to = HERE / "runs" / what / f"{which}-{id_}"
    shutil.rmtree(to, ignore_errors=True)
    shutil.copytree(HERE.parent / which, to, symlinks=True)
    diff = []
    for f in sorted({f for f, _, _ in edits}):
        was = text = (to / f).read_text() if (to / f).exists() else ""        # a file that isn't there yet: old is ""
        for g, old, new in edits:
            if g == f:
                if callable(old):
                    text = old(text)
                    continue
                assert text.count(old) == 1 or old == text == "", (which, id_, f, text.count(old), old)
                text = text.replace(old, new)
        assert text != was
        (to / f).write_text(text)
        diff += difflib.unified_diff(was.splitlines(True), text.splitlines(True), f"{which}/{f}", f"{which}-{id_}/{f}", n=1)
    return to, "".join(diff)


def run(command, cwd, limit=1200, env=CLEAN):
    t = time.time()
    try:
        r = subprocess.run(command, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=limit, text=True, errors="replace")
        return r.returncode, r.stdout, time.time() - t
    except subprocess.TimeoutExpired as e:
        return "no end", (e.stdout or b"").decode(errors="replace") if isinstance(e.stdout, bytes) else e.stdout or "", time.time() - t


def note(which, id_, **more):
    OUT.mkdir(exist_ok=True)
    f = OUT / f"{which}-{id_}.json"
    known = json.loads(f.read_text()) if f.exists() else {}
    known.update(more)
    f.write_text(json.dumps(known, indent=1))
    return known


def show(which, change):
    id_, kind, title, breaks, calls, edits, *more = change
    to, diff = copy(which, id_, edits, "shown")
    lib = to / "for-the-witness.dylib"
    how = more[0].get("build") if more else None            # another way to build, if the change is one that build.sh itself refuses
    code, said, took = run(["sh", "-c", how, str(lib)] if how else ["sh", "build.sh", str(lib)], to)
    built = lib
    if which == "2" and not how and code == 0:              # its build.sh takes a folder
        built = lib / "shuttle.dylib"
    if code != 0 or not built.exists():
        note(which, id_, kind=kind, title=title, breaks=breaks, calls=calls, diff=diff, built=False, build_said=said[-1500:])
        return f"{which}-{id_} doesn't build: {said.strip()[-600:]}"
    if not calls:
        code, said, _ = run([str(HERE / "stress"), str(built), "10", "7"], to)
        note(which, id_, kind=kind, title=title, breaks=breaks, calls=calls, diff=diff, built=True, ran=said, witness=code)
        return f"{which}-{id_} {title}: {said.strip()}"
    code, said, _ = run([str(HERE / "witness"), str(built), str(more[0].get("limit", 20) if more else 20), *calls], to)
    found = sorted({x[x.index("=> (") + 4] for x in said.splitlines() if "=> (" in x})
    note(which, id_, kind=kind, title=title, breaks=breaks, calls=calls, diff=diff, built=how or "build.sh", ran=said, witness=found)
    return f"{which}-{id_} {'as said' if found == [breaks] else '!! ' + str(found)} ({breaks}) {title}\n" + "".join(f"      {x}\n" for x in said.splitlines())


def verify(which, change):
    id_, kind, title, breaks, calls, edits, *more = change
    to, diff = copy(which, id_, edits, "verified")
    load_ = os.getloadavg()[0]
    code, said, took = run(["sh", "verify.sh"], to)
    there = (to / "shuttle.dylib").exists()
    left = sorted(x for x in os.listdir(to) if x not in os.listdir(HERE.parent / which))
    note(which, id_, kind=kind, title=title, breaks=breaks, calls=calls, diff=diff, exit=code, library=there, left=left, said=said, seconds=round(took, 1), load=round(load_), at=time.strftime("%F %T"))
    lines = [x for x in said.strip().splitlines() if not x.startswith("What C hands")]
    return f"{which}-{id_} exit {code} {'yes' if code == 0 else 'no'} after {took:.1f} s (load {load_:.0f}, library {there}, left {left}) {breaks or 'harmless'}: {title}\n" + "".join(f"      {x}\n" for x in lines[-14:])


def main():
    args = sys.argv[1:]
    source = "changes"
    if "--from" in args:
        i = args.index("--from")
        source = args[i + 1]
        del args[i:i + 2]
    what, which, *ids = args
    for change in load(source)[which]:
        if not ids or change[0] in ids:
            print({"show": show, "verify": verify}[what](which, change), flush=True)


if __name__ == "__main__":
    main()
