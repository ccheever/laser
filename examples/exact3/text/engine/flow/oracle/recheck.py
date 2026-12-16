"""Replay initially accepted faults after strengthening the boundary cases."""
import csv
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import shutil
import check as q
from sweep import units

results = q.oracle / "sweeps"
with (q.here / "mutation-survivors.tsv").open() as f:
    same = {(row["file"], row["line"], row["was"], row["became"]) for row in csv.DictReader(f, delimiter="\t")}


def faults(name):
    with (results / ("sweep-" + name + ".tsv")).open() as f:
        for row in csv.DictReader(f, delimiter="\t"):
            stalled = (name, row["line"], row["was"]) in (
                ("store", "37", "at<end"), ("whitespace", "61", "needs<0"))
            if row["result"] != "SURVIVED" and not stalled:
                continue
            key = tuple(row[k] for k in ("file", "line", "was", "became"))
            path, number, old, new = key
            lines = (q.here / path).read_text().splitlines(keepends=True)
            i = int(number)-1
            line = lines[i]
            assert line.strip() == row["source"], row
            pattern = re.escape(old)
            if old in ("or", "and", "not"):
                pattern = r"\b" + pattern + r"\b"
            elif old in ("<", ">"):
                pattern += r"(?!=)"
            matches = list(re.finditer(pattern, line))
            assert matches, row
            # kmutate does not identify which occurrence on the line was
            # changed. Probe every one and keep a single copy of duplicates.
            for match in matches:
                if key in same:
                    # The three comparisons on this line have distinct roles.
                    if (name,number,old)==("item_owner","145",">"):
                        if match.start()==33:
                            continue
                    elif len(matches)==1 or match==matches[0]:
                        continue
                lines[i] = line[:match.start()] + new.replace("(removed)", "") + line[match.end():]
                yield number, old, new, match.start(), "".join(lines)


def run(name):
    if name=="item_owner":
        import endpoint_checks
        return endpoint_checks.test(True)
    seen = set()
    survived = 0
    with tempfile.TemporaryDirectory(dir=q.scratch) as d:
        root = Path(d) / "copy"
        shutil.copytree(q.here, root)
        env = dict(os.environ, FLOW_REFERENCE=str(q.here), KMUTATE_ROOT=str(root))
        if name=="store":
            # Use the exact native owner driver for zero-length mutable
            # loans, which cannot be built with a K FixedArray of size 0.
            import sample
            sample.driver("item_owner")
            for f in ("fixed.c","libfixed.a"):
                shutil.copyfile(q.scratch/f,Path(d)/f)
            original=q.fragment(q.here/"store.lsrk")
            unit=(q.scratch/"store.lsrk").read_text()
            assert unit.count(original)==1

        def probe():
            if name=="store":
                changed=q.fragment(root/"store.lsrk")
                guard=q.item_cases.store_source().replace(original,changed)
                guard+=(q.oracle/"mapped_guards.lsrk").read_text()
                (root/"guard.lsrk").write_text(guard)
                result=subprocess.run([q.laser,"test","guard.lsrk","--target=native64","--json"],
                                      cwd=root,env=env,capture_output=True,text=True,timeout=180)
                import json
                report=json.loads(result.stdout)
                assert report["entry_errors"]==0 and not report["fuel_exhausted"]
                if result.returncode:
                    assert report["failed"]>0
                    return result
                import native_sample
                result=native_sample.link(root,"store",unit.replace(original,changed),Path(d))
                if result.returncode:
                    assert "s.text(0, 0, &mut text)" in result.stderr,result.stderr
                return result
            return subprocess.run(["python3", "oracle/sweep.py", name], cwd=root, env=env,
                                  capture_output=True, text=True, timeout=180)
        baseline = probe()
        assert baseline.returncode == 0, baseline.stderr
        for number, old, new, at, body in faults(name):
            if body in seen:
                continue
            seen.add(body)
            (root / (name + ".lsrk")).write_text(body)
            result = probe()
            if "AssertionError" in result.stderr or "No such file" in result.stderr:
                raise RuntimeError(result.stderr)
            status = "refused" if result.returncode else "SURVIVED"
            if "Mutation replay exceeded" in result.stderr:
                status = "timeout"
                if (name, old) not in (("store", "at<end"), ("whitespace", "needs<0")):
                    raise RuntimeError(result.stderr)
            print(name, number, old, new, at, status, sep="\t", flush=True)
            survived += int(result.returncode == 0)
    return survived


if __name__ == "__main__":
    if sum(run(name) for name in sys.argv[1:] or units):
        raise SystemExit("Unexplained mutation survivor")
