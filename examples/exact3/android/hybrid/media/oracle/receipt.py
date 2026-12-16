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


def core_hashes(inputs):
    # The window is an independent consumer. It changes no legacy
    # implementation, test or provider. The focused sweep uses only
    # setup.focus, never the Rust adapter installer in setup.py.
    names = [name for name in inputs if name != "media/window.lsrk"]
    shared = [ROOT / s for s in ("types.lsrk", "shared/nodes.lsrk", "oracle/check.py",
              "oracle/combined.py", "oracle/group.js", "oracle/group.lsrk", "oracle/review.py",
              "media/oracle/mutant.py", "media/oracle/replay.lsrk", "media/oracle/vectors.txt",
              "media/check.sh")]
    shared += [ROOT / s for s in names]
    shared += list((MEDIA / "vendor").rglob("*.lsrk"))
    focus = (ORACLE/"setup.py").read_text().split("def focus(",1)[1].split("def observe_href(",1)[0]
    return dict(graph=digest(shared), order=names, focus=hashlib.sha256(focus.encode()).hexdigest())


def verify_sweeps(inputs, config, mechanical):
    import window_check
    record = json.loads((ORACLE/"mutations.json").read_text())
    assert record["exact3"] == os.environ["EXACT3_PIN"]
    assert record["compiler"] == os.environ["K_PIN"], "compiler changed, retain provenance separately"
    assert record["core"] == core_hashes(inputs), "media release or tests changed"
    assert record["faults"] == [list(pair) for pair in config["CHANGES"]]
    results = mechanical["results"].copy()
    win = results.pop("media/window.lsrk")
    assert results == record["results"]
    assert win == record["window"]["results"]
    assert digest([ROOT / p for p in window_check.FILES]) == record["window"]["inputs"]
    for entry, row in record["files"].items():
        path = ROOT / entry
        assert row["source"] == digest([path])
        assert row["table"] == digest([ORACLE/(path.stem+".tsv")])
    assert digest([MEDIA/"mutation-survivors.tsv"]) == record["reasons"]
    assert set(record["files"]) == set(mechanical["results"])
    return record["faults"], dict(receipt_sha256=digest([ORACLE/"mutations.json"]),
               compiler=record["compiler"], directed="retained from baseline",
               command=record["directed_command"], window=record["window"])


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
    evidence = json.loads((WORK/"media.json").read_text())
    influence = json.loads((WORK/"influence/result.json").read_text())
    assert set(influence["refused"]) == set(evidence["adapter"]["bypass_refused"])
    owners = {key.split("_")[1] for key in influence["refused"] if key.endswith("_tail") and "_encode_" in key}
    assert owners == set(influence["membership"]) == {"vectors", "transforms", "video"}
    for owner, checks in influence["membership"].items():
        assert checks["case"] == f"membership::ah_{owner}_membership"
        assert checks["frames"] == ["patch", "whole"]
        for operation in ("skipped", "substituted"):
            assert set(checks[operation]) == {"ah_live_index", "ah_live_publish"}
    evidence["influence"] = influence
    evidence["windows"] = json.loads((WORK/"window-check/result.json").read_text())
    paired = json.loads((WORK / "paired/paired.json").read_text())
    contracts = json.loads((WORK / "contracts/result.json").read_text())
    assigned = coverage(paired, contracts)
    evidence.update(paired=paired, contracts=contracts, assigned=assigned)
    print("Verified", sum(map(len, assigned.values())), "cases in", len(assigned), "files")
    path.write_text(json.dumps(evidence, indent=2) + "\n")
