"""Record in evidence.json what one stage of the check ran and counted.

The reference stage starts the file afresh, so nothing in it outlives the run
that wrote it. A later stage must have run with the same tools.
"""
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys

kind, phase, command, logfile = sys.argv[1:]
path = Path("evidence.json")
log = Path(logfile).read_text()


def tool(*argv):
    return subprocess.run(argv, check=True, capture_output=True, text=True).stdout.strip()


identity = dict(rust_pin=os.environ.get("EXACT3_PIN", "unknown"),
                compiler_pin=os.environ.get("K_PIN") or os.environ.get("LASER_PIN", "unknown"),
                rustc=tool("rustc", "--version"), cargo=tool("cargo", "--version"),
                host=platform.platform())
if phase == "reference":
    data = dict(identity, rungs={})
else:
    data = json.loads(path.read_text())
    for key, value in identity.items():
        assert data[key] == value, key


def counts():
    totals = re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; 0 measured; 0 filtered out", log)
    assert totals and sum(int(p) for p, i in totals) > 0
    return dict(passed=sum(int(p) for p, i in totals), ignored=sum(int(i) for p, i in totals))


def lines(*words):
    return [line.strip() for line in log.splitlines() if any(word in line for word in words)]


if phase == "reference":
    data["reference"] = dict(command=command, **counts())
elif phase == "build":
    arms = re.search(r"(\d+)/(\d+) passed \(Native -O3 == ASan/UBSan == Pilot\)", log)
    assert arms[1] == arms[2]
    wasm = int(re.search(r"(\d+) Wasm tests passed", log)[1])
    pairs = re.findall(r"LEAN (\d+)/(\d+)", log)
    assert len(pairs) == 2
    data["rungs"]["1"] = dict(command=command, **{
        target: dict(approved=int(x), residual=int(y) - int(x))
        for target, (x, y) in zip(["native64", "wasm32"], pairs)})
    data["replay"] = dict(
        command=command, three_arm_passed=int(arms[1]), wasm_passed=wasm,
        vectors=int(re.search(r"(\d+) vector operations", log)[1]),
        differential=lines("comparisons", "draws,", "distinct verifier calls", "origins passed", "matched Rust on"))
elif phase == "mutate":
    killed = log.count("mutation refused")
    assert killed > 0 and "survived" not in log
    data["rungs"]["2"] = dict(replay=data.pop("replay"), command=command, mutations_refused=killed)
elif phase == "integrate":
    assert "2" in data["rungs"]
    crate, dependent, own = (("exact-data-crypto", "exact-js-ibex", 4) if kind == "crypto"
                             else ("exact-trust", "exact-delivery", 6))
    totals = counts()
    # R9: every K export the adapter claims is shown reached (skipk.sh).
    reached = re.search(r"(\d+) of (\d+) K exports shown reached through the adapter", log)
    assert reached and reached[1] == reached[2], "skip-K stage missing or incomplete"
    assert totals["passed"] > own and f"{own} passed; 0 failed" in log
    data["rungs"]["3"] = dict(command=command, crate=crate, crate_passed=own, dependent=dependent,
                              dependent_passed=totals["passed"] - own, ignored=totals["ignored"],
                              public_interface=lines("public state comparisons", "generated metadata sets", "public rows compared", "public 2^32+77"),
                              skip_k=lines("adapter reaches K", "shown reached through the adapter"))
else:
    raise ValueError(phase)
path.write_text(json.dumps(data, indent=2) + "\n")
