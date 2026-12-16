"""Verify previous fixed-vector refusals, or refresh one changed target in scratch."""
import hashlib
import json
import os
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent


def digest(data):
    return hashlib.sha256(data).hexdigest()


def encoded(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


def inputs(group, target, entry, vectors):
    # Hash the files actually imported by the focused, generated test, including
    # the concatenated archive compressor and its private streaming extension.
    staged = {}
    pending = [entry]
    while pending:
        path = pending.pop()
        if path.name in staged:
            continue
        source = path.read_bytes()
        staged[path.name] = digest(source)
        for name in re.findall(rb'(?m)^from "([^"]+)" import ', source):
            pending.append(path.parent / name.decode())
    if target not in staged:
        raise ValueError(f"{entry.name} does not import {target}")
    scripts = [HERE/"test_report.py", HERE/"seeded.py", Path("check.sh")]
    if group == "reports":
        scripts += [HERE/"check.py", HERE/"replay.py"]
    elif group == "native":
        scripts += [Path("oracle/check.py")]
    else:
        scripts += [HERE/"group.py", Path("oracle/spec.py")]
        if group == "archive":
            scripts += [HERE/"archive_digest.py"]
    paths = [*scripts, *vectors]
    raw = {str(p.resolve().relative_to(HERE.parent)): digest(p.read_bytes()) for p in paths}
    return dict(compiler=os.environ["K_PIN"], exact3=os.environ["EXACT3_PIN"],
                files=raw, staged=staged)


def check(group, work, edits, prepare, test, refresh=False):
    # Each driver supplies its original, focused replay. A normal check can
    # never write or bless the lock, even on a missing entry.
    targets = {}
    for target, label, before, after in edits:
        targets.setdefault(target, []).append((label, before, after))
    selected = sys.argv[2:] if refresh else []
    if refresh and (len(selected) != 1 or selected[0] not in targets):
        sys.exit("seed expects one of " + ", ".join(targets))
    results = {}
    for name, changes in targets.items():
        if refresh and name != selected[0]:
            continue
        path = work/name
        source = path.read_text()
        if not 1 <= len(changes) <= 40 or any(source.count(a) != 1 or a == b for _, a, b in changes):
            sys.exit(f"{group}/{name}: invalid seed list")
        entry, vectors = prepare(name)
        fingerprint = inputs(group, name, entry, vectors)
        fingerprint["edits"] = digest(encoded(changes))
        # Group writers can supersede a lead record without leaving their directory.
        record = Path("oracle/seeded", path.stem+".json")
        if refresh:
            test(False)
            refused = {}
            for label, before, after in changes:
                try:
                    path.write_text(source.replace(before, after))
                    refused[label] = test(True)
                finally:
                    path.write_text(source)
            payload = dict(inputs=fingerprint, refused=refused)
            record.parent.mkdir(exist_ok=True)
            record.write_text(json.dumps(dict(**payload, sha256=digest(encoded(payload))), indent=2)+"\n")
        elif not record.exists():
            record = HERE/"seeded"/group/record.name
        data = json.loads(record.read_bytes()) if record.is_file() else {}
        checksum = data.pop("sha256", None)
        refused = data.get("refused", {})
        if (checksum != digest(encoded(data)) or data.get("inputs") != fingerprint
                or set(refused) != {label for label, _, _ in changes}
                or len(refused) != len(changes) or results.keys() & refused.keys()
                or any(type(n) is not int or n <= 0 for n in refused.values())):
            sys.exit(f"{group}/{name}: stale or missing seeded evidence. Review inputs and run ./check.sh seed {name} in the owning directory.")
        results.update(refused)
    print(f"{group}: verified {len(results)} fixed-vector refusals", flush=True)
    return results
