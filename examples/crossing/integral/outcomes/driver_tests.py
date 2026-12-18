"""Check the positive replay path with stale evidence, including under python -O."""
import json
import os
from pathlib import Path
import sys
import tempfile

from run import SCAN, SLIDE, build, check, require, verify_link


def refused(label, reason, fn, *args):
    try:
        fn(*args)
    except ValueError as error:
        require(reason in str(error), str(error))
        print(label, "refused")
        return
    raise RuntimeError(f"{label} accepted")


def verify(root, task, old, new, reason):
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
        refused("listing differs from proof", "Tactic `decide` proved",
                check, t, unit, lemma, "StaleImage", None, wrong)
        require(unit.count(old) == 1, "expected one changed operation")
        refused("wrong portable result", reason, check, t,
                unit.replace(old, new), lemma, "StaleSource", None, image)


if __name__ == "__main__":
    root = Path(sys.argv[1]).resolve()
    verify(root, SLIDE, "K.minus", "K.plus", "unsolved goals")
    verify(root, SCAN, "(K.get 62) (K.get 6)", "(K.get 62) (K.get 5)", "unsolved goals")
