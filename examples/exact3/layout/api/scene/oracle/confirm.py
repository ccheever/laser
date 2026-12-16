"""Rerun kmutate's survivors against every committed vector and K test.

kmutate tries each fault against a quick subset (oracle/fault.py). A fault
that subset accepts is seeded again, at the same offset, into a copy whose
test run holds all vectors, private tests, regressions and root cases.
"""
from concurrent.futures import ThreadPoolExecutor
import importlib.machinery
import importlib.util
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def kmutate():
    path = shutil.which("kmutate")
    loader = importlib.machinery.SourceFileLoader("kmutate_faults", path)
    spec = importlib.util.spec_from_loader(loader.name, loader)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


def candidates(file, survivors):
    """Every fault whose (line, was, became) matches a survivor row."""
    src = file.read_text()
    wanted = {(int(r["line"]), r["was"], r["became"]) for r in survivors}
    found = []
    for cls, s, e, rep in kmutate().faults(src):
        key = (src.count("\n", 0, s) + 1, src[s:e].strip(), rep.strip() or "(removed)")
        if key in wanted:
            found.append((key, src[:s] + rep + src[e:]))
    return found


def confirm(file, survivors, env, jobs, timeout):
    found = candidates(file, survivors)
    tmp = Path(tempfile.mkdtemp(prefix="confirm-", dir=env.get("TMPDIR")))
    skip = shutil.ignore_patterns("target", ".git", "laser-cache", "node_modules")
    # Freeze the tests once, so an edit during a long run cannot change
    # what later mutants are checked against.
    frozen = tmp / "frozen"
    shutil.copytree(".", frozen, symlinks=True, ignore=skip)

    def one(item):
        i, (key, text) = item
        d = tmp / f"m{i}"
        shutil.copytree(frozen, d, symlinks=True)
        (d / file).write_text(text)
        p = subprocess.Popen(["python3", "-B", "oracle/fault.py", file.stem], cwd=d,
                             env=dict(env, SCENE_FULL="1"), stdout=subprocess.DEVNULL,
                             stderr=subprocess.DEVNULL, start_new_session=True)
        try:
            code = p.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, 9)  # the group this call started, and nothing else
            p.wait()
            code = "timeout"
        shutil.rmtree(d, ignore_errors=True)
        return key, "SURVIVED" if code == 0 else "timeout" if code == "timeout" else "refused"

    try:
        with ThreadPoolExecutor(jobs) as ex:
            results = list(ex.map(one, enumerate(found)))
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    # A row survives if any fault with its key survives.
    verdict = {}
    for key, result in results:
        if verdict.get(key) != "SURVIVED":
            verdict[key] = result
    return verdict
