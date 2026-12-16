"""Use the lead driver. Add flight and session for the capability-door tests."""
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import sys

sys.path.insert(0, str(Path.cwd() / "oracle"))
import group
import trials
import directed
import sweep_lock


keyfile = group.oracle / "mutation-key.json"


def source_keys():
    return {p.name: hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(group.root.glob("*.lsrk"))}


def replay_key():
    files = [group.work / name for name in
             ("cases.lsrk", "types.lsrk", "error.lsrk", "text.lsrk")]
    files.append(group.c.ROOT / "oracle/group.js")
    return hashlib.sha256(b"".join(hashlib.sha256(p.read_bytes()).digest()
                                   for p in files)).hexdigest()


def check_bindings(result):
    assert result["compiler"] == os.environ["K_PIN"]
    abi = (group.work / "abi/hybrid.rs").read_text()
    assert result["compiler"][:12] in abi.splitlines()[0]
    used = set()
    for path in (group.oracle / "adapter").glob("*.rs"):
        used.update(re.findall(r"\bk::(ah_\w+)\(", path.read_text()))
    used.update(re.findall(r"\bvalues_k::(\w+)\(", (group.oracle/"adapter/value.rs").read_text()))
    entries=runpy.run_path(str(group.oracle/"setup.py"))["FAULTS"]
    assert used==set(entries), sorted(used.symmetric_difference(entries))
    capture=(group.work/"capture.log").read_text()
    controls={}
    for entry in sorted(used):
        _,target,case=entries[entry]
        failed=(group.work/f"bypass_{entry}.log").read_text()
        names=set(re.findall(r"^test (\S+) \.\.\. FAILED$",failed,re.M))
        original=set(re.findall(r"^test (\S+) \.\.\. ok$",capture,re.M))
        matched=sorted(n for n in names & original if case in n)
        assert matched,(entry,case,names)
        controls[entry]=matched
    result["adapter"]["stock_pass_bypass_fail"]=controls
    missing = used - set(result["adapter"]["bypass_refused"])
    assert used and not missing, sorted(missing)
    result["adapter"]["effect_entries"] = sorted(used)


def check_cases(adapter):
    log = (group.work / "integrated.log").read_text()
    cases = re.findall(r"^test (capability_door::\w+) \.\.\. ok$", log, re.M)
    reference = Path(os.environ["RUST_TREE"]) / "android/hybrid/tests/apps/capability_door.rs"
    names = re.findall(r"#\[test\]\s*fn (\w+)", reference.read_text())
    assert cases and set(cases) == {"capability_door::" + name for name in names}
    adapter["capability_door"] = cases
    probes = re.findall(r"^test ((?:\w+::)*ah_\w+) \.\.\. ok$", log, re.M)
    assert "ah_simultaneous_requests" in probes
    adapter["extra_probes"] = probes
    adapter["upstream_passed"] = adapter["passed"] - len(probes)
    adapter["ignored_cases"] = re.findall(r"^test (\S+) \.\.\. ignored", log, re.M)
    assert adapter["ignored"] == len(adapter["ignored_cases"])


def check_replay(info):
    # Confirm the complete entry and every exported test independently
    # of the lead driver's text summary.
    cmd = [group.c.LASER, "test", "cases.lsrk", "--json", "--pilot-fuel",
           "200000000", "--native-timeout-ms", "3600000"]
    report = json.loads(group.c.run(cmd))
    assert report["ok"] and not report["entry_errors"] and not report["fuel_exhausted"]
    entry, = report["entries"]
    assert entry["path"] == "cases.lsrk" and entry["status"] == "complete"
    assert report["passed"] == info["tests"] == len(entry["tests"])
    assert all(t["status"] == "passed" for t in entry["tests"])
    info["test_names"] = [t["name"] for t in entry["tests"]]
    info["builds"] = report["arms"]
    info["inputs"] = ["effects"]
    info["sha256"] = hashlib.sha256((group.work / "cases.lsrk").read_bytes()).hexdigest()


group.mode="check"
group.review.directed=directed.directed
lock=sweep_lock.verify()

# Keep the replay graph independent of the installed adapters. The
# capture is made on Rust and all three replays use only this group.
groups = ["effects", "flight", "session"]
assert [n for n in group.combined.groups() if n in groups] == groups
group.inputs = group.combined.joined(group.work, groups)
os.environ["AH_EFFECTS_JOINED"] = "1"
group.main()
evidence = group.root / "evidence.json"
result = json.loads(evidence.read_text())
check_bindings(result)
check_cases(result["adapter"])
check_replay(result["replay"])
result["commands"] = group.c.LOG
result["adapter"]["groups"] = groups
result["rustflags"] = group.c.FLAGS
if not keyfile.exists() or source_keys() != json.loads(keyfile.read_text()):
    raise SystemExit("stale mutation results, sweep the edited file")
result["mechanical"]["source_keys"] = source_keys()
result["replay"]["graph_key"] = replay_key()
counts = list(map(int, (group.work / "samples.txt").read_text().split()))
assert counts[0] >= 1_000_000 and counts[0] == sum(counts[1:]) and min(counts) > 0
result["native"]["local_sample_decode"] = counts
result["mechanical"]["refresh"] = "./check.sh sweep SUBJECT"
result["mechanical"]["inputs"]=lock
result["mechanical"]["directed_key"]=directed.sha(group.oracle/"directed.json")
result["source_contracts"]=trials.contracts("check")
for suite,observed in result["source_contracts"]["observations"].items():
    log=(group.work/"integrated.log").read_text()
    rust=Path(os.environ["RUST_TREE"])/"android/hybrid/tests"/(suite+".rs")
    names=re.findall(r"#\[test\]\s*fn (\w+)",rust.read_text())
    assert observed["case"] in names
    assert all(f"test {name} ... ok" in log for name in names),names
    observed["upstream_passed"]=names
result["rollover"]=trials.rollover(group.work)
result["focused"]={s:trials.focused(s,group.program,group.work,"check") for s in ["deadlines","carrier","transport","fragments"]}
evidence.write_text(json.dumps(result, indent=2) + "\n")
print("Upstream", result["adapter"]["upstream_passed"],
      "extra", len(result["adapter"]["extra_probes"]), "ignored", result["adapter"]["ignored"])
