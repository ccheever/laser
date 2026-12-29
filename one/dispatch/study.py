"""Diagnostic only. Measure a single large byte dispatch in a generated partial-correctness question."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import re
import resource
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "r"))
import laser
import safety
import stops
from laws import look_at_all


def require(ok, why):
    if not ok:
        raise ValueError(why)


def generate(path, name):
    g = laser.program(path)
    look_at_all(g)
    laser.check(g)
    model = safety.Model(path)
    q = stops.question(model, model.decls[name])
    # Exactly one fixed conservative question. No guesses, return probe, retries or cache.
    text = stops.UNSEEN + "#define ROUGH\n" + stops.left(None) + stops.with_(q, ())
    return stops.placed(stops.BODY.sub(r"\1", text), set())


LABEL = re.compile(r"^    (?:case \(\(u8\)(\d+)ull\)|default):$", re.M)
SEEN = "laser_first_arm_seen"


class Cases:
    """Accept only the switch shape emitted by match_word for individual u8 labels."""
    def __init__(self, text):
        require(text.count(stops.LOUD) == 1 and SEEN not in text, "unexpected procedure")
        start, entry = text.split(stops.LOUD)
        require(entry.count("\nvoid question(void)") == 1, "ambiguous entry")
        body, self.tail = entry.split("\nvoid question(void)")
        opening = re.match(r"\nstatic [^\n{}]*\) \{\n", body)
        require(opening and body.count("switch (") == 1 and "goto *" not in body, "expected one direct switch")
        self.start = start + stops.LOUD + opening[0]
        self.body = body[opening.end():]
        self.labels = list(LABEL.finditer(self.body))
        self.keys = [int(m[1]) if m[1] else None for m in self.labels]
        require(len(self.keys) >= 2 and self.keys[-1] is None and
                len(set(self.keys)) == len(self.keys) and all(0 <= k < 256 for k in self.keys[:-1]),
                "duplicate, invalid or missing byte label or default")
        require(len(re.findall(r"\b(?:case|default)\b", self.body)) == len(self.keys), "unrecognized label")
        require(re.search(r"    switch \([^\n]+\) \{\n\Z", self.body[:self.labels[0].start()]), "unexpected selector")
        ends = [m.start() for m in self.labels[1:]]
        last = self.body.find("    } break;\n    }\n", self.labels[-1].end())
        require(last >= 0, "missing switch end")
        for m, end in zip(self.labels, ends + [last + len("    } break;\n")]):
            arm = self.body[m.end():end]
            require(arm.startswith("\n    {\n") and arm.endswith("    } break;\n") and
                    arm.count("    } break;\n") == 1, "unsupported arm shape")

    def restrict(self, index):
        # @ref LLP 0068.034.001#revisions-before-the-trial — no constraint on visits after the first.
        require(0 <= index < len(self.labels), "missing arm")
        selected = self.labels[index].start()

        def tag(m):
            guard = "" if m.start() == selected else f" __CPROVER_assume({SEEN});"
            return m[0] + guard + f" {SEEN} = 1;"

        # The solver starts a fresh program for each arm. One flag must cover
        # all calls and loop visits in that program, including a second call.
        return (self.start + f"    static bool {SEEN} = 0;\n" + LABEL.sub(tag, self.body)
                + "\nvoid question(void)" + self.tail)


def unique(pairs):
    data = dict(pairs)
    require(len(data) == len(pairs), "duplicate solver field")
    return data


def invalid_number(_):
    raise ValueError("non-JSON constant")


def inventory(rows, key):
    require(isinstance(rows, list) and rows and all(isinstance(r, dict) and
            isinstance(r.get(key), str) and r[key] and isinstance(r.get("description"), str) for r in rows),
            "invalid property names or descriptions")
    result = {r[key]: r["description"] for r in rows}
    require(len(result) == len(rows), "duplicate property")
    return result


def prover(text, seconds, listing=False):
    # Same solver settings as stops.asked, with a machine-readable full property list.
    with tempfile.TemporaryDirectory() as tmp:
        c = Path(tmp) / "question.c"
        c.write_text(text)
        cmd = [str(laser.CBMC), str(c), "--function", "question", "--unwind", "66", "--unwinding-assertions",
               "--no-standard-checks", "--no-self-loops-to-assumptions", "--object-bits", "12", "--slice-formula",
               "--sat-solver", "cadical", "--verbosity", "4", "--json-ui"]
        result = stops.run(cmd + (["--show-properties"] if listing else []), seconds, ())
        data = json.loads(result.stdout, object_pairs_hook=unique, parse_constant=invalid_number)
        require(isinstance(data, list) and all(isinstance(d, dict) for d in data), "malformed solver response")
        require(not any(d.get("messageType") == "ERROR" for d in data), "solver error")
        if listing:
            require(result.returncode == 0, "listing failed")
            (rows,) = [r["properties"] for r in data if "properties" in r]
            return inventory(rows, "name")
        (rows,) = [r["result"] for r in data if "result" in r]
        (verdict,) = [r["cProverStatus"] for r in data if "cProverStatus" in r]
        return rows, verdict, result.returncode


def classify(manifest, rows, verdict, code):
    require(inventory(rows, "property") == manifest, "property list changed")
    require(all(r["status"] in ("SUCCESS", "FAILURE") for r in rows), "unknown property")
    # Names in an application-specific question remain local. Number properties in manifest order.
    failed_ids = {r["property"] for r in rows if r["status"] == "FAILURE"}
    failed = [i for i, key in enumerate(manifest) if key in failed_ids]
    require((verdict, code) == (("failure", 10) if failed else ("success", 0)), "inconsistent solver status")
    return failed


INVALID = (ValueError, KeyError, TypeError, IndexError, OSError, subprocess.SubprocessError, RecursionError)


def solve(text, manifest, seconds):
    start = time.monotonic()
    try:
        failures = classify(manifest, *prover(text, seconds))
        row = dict(status="open" if failures else "answered", failed=failures)
    except subprocess.TimeoutExpired:
        row = dict(status="timeout")
    except INVALID:
        # Preserve independent measurements without exporting any private solver diagnostics.
        row = dict(status="invalid")
    return dict(row, wall_seconds=round(time.monotonic() - start, 3))


def cpu():
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime


def study(text, seconds=10, jobs=3, control=False):
    try:
        manifest = prover(text, seconds, listing=True)
        parts = Cases(text)
    except INVALID:
        return dict(comparison="invalid", stage="inventory or switch")
    result = dict(scope="Local diagnostic only. No reachability, stack, termination or executable result.",
                  budget_seconds=seconds, jobs=jobs, labels=len(parts.keys), properties=len(manifest),
                  manifest_sha256=hashlib.sha256(json.dumps(list(manifest.items())).encode()).hexdigest())
    start = cpu()
    result["whole"] = solve(text, manifest, seconds)
    result["whole"]["child_cpu_seconds"] = round(cpu() - start, 3)
    if not control and result["whole"]["status"] != "timeout":
        result["comparison"] = "invalid" if result["whole"]["status"] == "invalid" else "not split"
        return result

    def measure(i):
        return dict(arm=i, **solve(parts.restrict(i), manifest, seconds))

    wall, start = time.monotonic(), cpu()
    with ThreadPoolExecutor(jobs) as pool:
        rows = list(pool.map(measure, range(len(parts.keys))))
    invalid = any(r["status"] == "invalid" for r in [result["whole"], *rows])
    incomplete = any(r["status"] == "timeout" for r in rows)
    if control and not invalid and not incomplete and result["whole"]["status"] != "timeout":
        aggregate = set().union(*(row["failed"] for row in rows))
        invalid = aggregate != set(result["whole"]["failed"])
    result["comparison"] = "invalid" if invalid else "incomplete" if incomplete else "all cases answered"
    result.update(rows=rows, split_wall_seconds=round(time.monotonic() - wall, 3),
                  split_child_cpu_seconds=round(cpu() - start, 3))
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("file", type=Path)
    parser.add_argument("function")
    args = parser.parse_args()
    laser.begin()
    report = study(generate(args.file.resolve(), args.function))
    print(json.dumps(report, indent=2))
    sys.exit(int(report["comparison"] in ("invalid", "incomplete")))
