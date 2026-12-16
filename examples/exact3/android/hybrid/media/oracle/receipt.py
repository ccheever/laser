"""Bind the sampled edits to their release, replay and fixed Rust observations."""
import hashlib
import json
import os
from pathlib import Path
import re

ROOT = Path.cwd()
WORK = Path(os.environ["TMPDIR"])
MEDIA = ROOT / "media"
ORACLE = MEDIA / "oracle"
TESTS = ("video", "vectors", "symbols", "transforms_href", "image_placeholder")


def digest(paths):
    h = hashlib.sha256()
    for path in sorted(set(paths)):
        blob = path.read_bytes()
        if path == MEDIA / "check.sh":
            # 'mutant' execs and exits here. Other modes do not run.
            blob = blob.split(b'if [[ "${1:-}" == paired ]]')[0]
        h.update(str(path.relative_to(ROOT)).encode() + b"\0")
        h.update(hashlib.sha256(blob).digest())
    return h.hexdigest()


def lock(evidence):
    paths = [ROOT / s for s in evidence["inputs"]]
    paths.extend(ROOT / s for s in ("types.lsrk", "shared/nodes.lsrk", "oracle/check.py",
                 "oracle/combined.py", "oracle/group.js", "oracle/group.lsrk"))
    paths.extend(MEDIA / s for s in ("check.sh", "join.txt", "oracle/mutant.py",
                 "oracle/replay.lsrk", "oracle/setup.py", "oracle/vectors.txt"))
    tables = [ORACLE / (p.stem + ".tsv") for p in MEDIA.glob("*.lsrk")]
    tables.append(MEDIA / "mutation-survivors.tsv")
    return dict(compiler=evidence["compiler"], exact3=evidence["exact3"],
                inputs_sha256=digest(paths), results_sha256=digest(tables),
                results=evidence["mechanical"]["results"])


def coverage(paired, contracts):
    # Fail on a new case or configuration gap even if the global count
    # and counts of K calls elsewhere in the integration binary still match.
    modes = ("full", "omitted")
    hits = {mode: paired[mode]["calls"] for mode in modes}
    assigned = {}
    for test in TESTS:
        path = Path(os.environ["RUST_TREE"]) / "android/hybrid/tests" / (test + ".rs")
        cases = re.findall(r"#\[test\]\s*fn (\w+)\(", path.read_text())
        assert cases
        assigned[test] = {}
        for case in cases:
            seen = []
            for mode in modes:
                for name, calls in hits[mode].items():
                    if name.split("::")[-1] == case and calls:
                        seen.append(mode)
            if case in contracts["cases"]:
                seen.append("queries")
            assert seen, case
            if case.startswith(("unlinked_", "transforms_only_build")):
                assert "omitted" in seen, case
            elif case not in contracts["cases"]:
                assert "full" in seen, case
            assert any(name.split("::")[-1] == case for mode in modes for name in hits[mode]), case
            assigned[test][case] = seen
    return assigned


if __name__ == "__main__":
    path = MEDIA / "evidence.json"
    evidence = json.loads(path.read_text())
    receipt = lock(evidence)
    record = ORACLE / "mutations.json"
    if evidence["mechanical"]["fresh"]:
        record.write_text(json.dumps(receipt, indent=2) + "\n")
    assert receipt == json.loads(record.read_text()), "repeat the mutation sweep with ./check.sh audit"
    evidence["mechanical"].update({k: v for k,v in receipt.items() if k.endswith("sha256")})
    paired = json.loads((WORK / "paired/paired.json").read_text())
    contracts = json.loads((WORK / "contracts/result.json").read_text())
    assigned = coverage(paired, contracts)
    evidence.update(paired=paired, contracts=contracts, assigned=assigned)
    print("Verified", sum(map(len, assigned.values())), "cases in", len(assigned), "files")
    path.write_text(json.dumps(evidence, indent=2) + "\n")
