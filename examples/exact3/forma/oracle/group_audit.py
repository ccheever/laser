"""Audit K against the group's committed vector data, one source per copy."""
import csv
import json
import os
import re
import subprocess
import sys
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

group = Path(sys.argv[1])
out = Path(os.environ["CARGO_TARGET_DIR"]) / ("forma-audit-" + group.name)
out.mkdir(exist_ok=True, parents=True)
source = ('if [ -n "${LANE_ROOT:-}" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; '
          'then . "$LANE_ROOT/lane-env.sh"; fi; ')
modules = {p.stem: p for p in sorted(group.glob("*.lsrk")) if not p.name.startswith("test_")}
if group.name=="shared":
    for helper in sorted((group/"probe").glob("*.lsrk")):
        assert helper.stem not in modules
        modules[helper.stem]=helper
subset = set(sys.argv[2:]) or set(modules)
recorded = subset == {"recorded"}
if recorded:
    with (group / "oracle/mutation-audit.tsv").open() as stream:
        saved = list(csv.DictReader(stream, delimiter="\t"))
    assert set(row["file"] for row in saved) == set(map(str, modules.values()))
if recorded or subset == {"collect"}:
    subset = set()
assert subset <= modules.keys(), subset - modules.keys()

# Prepare the exact same release probe once. Only the selected source
# changes between copies. Keep it verbatim at its relative path and let
# kmutate copy the two immutable halves with it, including every test.
if subset and group.name!="shared":
    probe = subprocess.check_output([sys.executable, "oracle/group.py", group.name, "probe-source"])
driver = """import os, subprocess, sys
from pathlib import Path
p=Path('probe.lsrk')
p.write_bytes(Path('before').read_bytes()+Path(sys.argv[1]).read_bytes()+Path('after').read_bytes())
r=subprocess.run([os.environ['LASER'],'run',p,'--entry','main','--release'],stdout=subprocess.PIPE)
sys.exit(0 if r.returncode==0 and r.stdout.strip()==b'0' else 1)
"""

def checker_campaign(folder, path):
    # Link the same consumer to the freshly mutated sibling or kernel.
    # The ordinary API check exercises these callers on all arms.
    target = folder / "shared"
    tests = (target / "test_probe.lsrk").read_text()
    if path == group / "probe.lsrk":
        from probe_cases import failing_providers
        tests = failing_providers(target, tests)
    if path == group / "probe/checker.lsrk":
        from probe_cases import checker_limits
        tests = checker_limits(target, tests)
    if path == group / "probe/operands.lsrk":
        from probe_cases import operand_limits
        tests = operand_limits(target, tests)
    if path == group / "probe/packet.lsrk":
        from probe_cases import packet_limits
        tests = packet_limits(target, tests)
    entries = re.findall(r"^pub fn (test_\w+)\(\) -> bool:", tests, re.M)
    assert len(entries) == 1 + len(json.loads((group / "oracle/checked.json").read_text()))
    runner = tests + "\npub fn main() -> u32:\n"
    for i, entry in enumerate(entries, 1):
        runner += f"\tif not {entry}(): return {i}\n"
    (target / "runner.lsrk").write_text(runner + "\treturn 0\n")
    body = "import os, subprocess, sys\nfrom pathlib import Path\n"
    if path.parent != group:
        (folder / path).parent.mkdir(exist_ok=True)
        raw = path.read_bytes()
        (folder / path).write_bytes(raw)
        kernel = (target / "forma_probe_kernel.lsrk").read_bytes()
        assert kernel.count(raw) == 1
        before, after = kernel.split(raw)
        (folder/"before").write_bytes(before)
        (folder/"after").write_bytes(after)
        body += "Path('shared/forma_probe_kernel.lsrk').write_bytes(Path('before').read_bytes()+Path(sys.argv[1]).read_bytes()+Path('after').read_bytes())\n"
    else:
        assert path.read_bytes() == (folder / path).read_bytes()
    # A fault can turn the selected-row walk into an infinite loop.
    # Use per-process CPU time so a busy host does not eat the budget.
    body += "import resource\nresource.setrlimit(resource.RLIMIT_CPU, (120, 125))\n"
    body += driver[driver.index("r=subprocess.run"):].replace(",p,", ",'shared/runner.lsrk',")
    (folder / "driver.py").write_text(body)
    return source + "python3 driver.py " + str(path)


# Publish only a completed campaign. A selective rerun must not delete
# the previous sample while another command is still reading it.
checked = group / "oracle/mutation-checked.txt"
guards = set(checked.read_text().split()) if checked.exists() else set()
assert guards <= modules.keys()
for name, path in modules.items():
    if name not in subset:
        continue
    with TemporaryDirectory(dir=out) as directory:
        table = Path(directory) / (name + ".tsv")
        module = path.read_bytes()
        folder = Path(directory) / "input"
        (folder / group).mkdir(parents=True)
        timeout="120"
        if group.name=="shared":
            from vendor import stage
            stage(folder / group, tests=True)
            if name=="probe" or path.parent!=group:
                cmd = checker_campaign(folder, path)
                timeout="3600"
            else:
                cmd=source+'"$LASER" test shared/test_'+name+'.lsrk'
        elif probe.count(module) == 1:
            before, after = probe.split(module)
            (folder / path).write_bytes(module)
            (folder / 'before').write_bytes(before)
            (folder / 'after').write_bytes(after)
            script = driver.replace(",'--release'", "") if name in guards else driver
            (folder / 'driver.py').write_text(script)
            cmd = source + 'python3 driver.py ' + str(path)
        else:
            # The join can strip imports from some modules.
            folder = Path('.')
            cmd = source + 'python3 oracle/group.py ' + group.name + ' mutate'
        rc = subprocess.run(["kmutate", path, "--root", ".", "--run", cmd, "--seed", "1",
                             "--max", "40", "--timeout", timeout, "--jobs", "1", "--out", table.resolve()],
                            cwd=folder).returncode
        assert rc in (0, 1) and table.is_file(), path
        table.replace(out / table.name)

rows = []
counts = {}
for name, path in modules.items():
    if subset and name not in subset:
        continue
    if recorded:
        cases = [row for row in saved if row["file"] == str(path)]
    else:
        with (out / (name + ".tsv")).open() as stream:
            cases = list(csv.DictReader(stream, delimiter="\t"))
    assert 0 < len(cases) <= 40
    lines = path.read_text().splitlines()
    for row in cases:
        assert row["file"] == str(path)
        assert lines[int(row["line"])-1].strip() == row["source"].strip()
        assert row["result"] in ("refused", "SURVIVED"), row
        if not recorded:
            del row["seconds"]
    counts[str(path)] = dict(Counter(r["result"] for r in cases))
    rows.extend(cases)
if not recorded:
    print(counts, flush=True)


def key(row):
    return tuple(row[x] for x in ("file", "line", "was", "became"))


actual = Counter(key(r) for r in rows if r["result"] != "refused")
why = group / "mutation-survivors.tsv"
expected = Counter()
if why.exists():
    with why.open() as stream:
        expected.update(key(r) for r in csv.DictReader(stream, delimiter="\t")
                        if r["reason"].strip() and r["file"] in counts)
assert actual == expected, (actual - expected, expected - actual)
if recorded:
    import hashlib
    assert counts == json.loads((group / "oracle/mutation-audit.json").read_text())
    print(json.dumps(dict(command=f"./{group}/check.sh audit", seeded=len(rows),
                          refused=sum(r["result"] == "refused" for r in rows),
                          equivalent=sum(actual.values()),
                          table_sha256=hashlib.sha256((group / "oracle/mutation-audit.tsv").read_bytes()).hexdigest())))
elif len(counts) == len(modules):
    with open(group / "oracle/mutation-audit.tsv", "w") as f:
        writer = csv.DictWriter(f, fieldnames=rows[0], delimiter="\t", lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    (group / "oracle/mutation-audit.json").write_text(json.dumps(counts, indent=2) + "\n")
