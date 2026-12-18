"""Check the positive replay path with stale evidence, including under python -O."""
import json
import os
from pathlib import Path
import sys
import tempfile

from run import SCAN, SLIDE, build, check, replacements, require, verify_link


def refused(label, reason, fn, *args):
    try:
        fn(*args)
    except ValueError as error:
        require(reason in str(error), str(error))
        print(label, "refused")
        return
    raise RuntimeError(f"{label} accepted")


def verify(root, task, old, new):
    src, graph, name, lemma = task
    w = root / name
    unit = (w / "question").read_text()
    image = (w / "image").read_bytes()
    record = json.loads((w / (name + ".json")).read_text())
    listing = json.loads(build.run(w, os.environ["LASER"], "query", "region", src, graph, "--json"))
    verify_link(w, name, record, listing)
    for field in ("direct_leaf_blake3", "value_input_blake3", "caller_value_input_blake3"):
        refused(field, "link mismatch", verify_link, w, name, {**record, field: ""}, listing)
    refused("no direct site", "unverified call site", verify_link, w, name,
            {**record, "direct_site_checked": False}, listing)
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        wrong = bytes([image[0] ^ 1]) + image[1:]
        check(t, unit, lemma, "StaleImage", ("matchedImage", "Tactic `decide` proved"), wrong)
        require(unit.count(old) == 1, "expected one changed operation")
        check(t, unit.replace(old, new), lemma, "StaleSource", ("quoted", "unsolved goals"), image)


def crossed(root, stem, task):
    src, graph, name, _ = task
    w = root / stem
    current = json.loads((w / (name + ".json")).read_text())
    baseline = json.loads((root / name / (name + ".json")).read_text())
    listing = json.loads(build.run(w, os.environ["LASER"], "query", "region", src, graph, "--json"))
    verify_link(w, name, current, listing)
    require(current["source_blake3"] == baseline["source_blake3"], "portable source changed")
    for field in ("direct_leaf_blake3", "value_input_blake3", "caller_value_input_blake3"):
        require(current[field] != baseline[field], "same " + field)
        refused(stem + " crossed " + field, "link mismatch", verify_link, w, name,
                {**current, field: baseline[field]}, listing)


if __name__ == "__main__":
    root = Path(sys.argv[1]).resolve()
    if sys.argv[2:] == ["--schedules"]:
        for stem, task in replacements():
            crossed(root, stem, task)
    else:
        require(len(sys.argv) == 2, "expected RESULTS [--schedules]")
    verify(root, SLIDE, "K.minus", "K.plus")
    verify(root, SCAN, "(K.get 62) (K.get 6)", "(K.get 62) (K.get 5)")
