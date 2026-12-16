"""Replay all vector families transitively affected by a kmutate file."""
import os
import re
import sys
from pathlib import Path

os.environ["WORK"] = os.environ.get("KMUTATE_ROOT", os.environ["TMPDIR"])
from check import native_tests, focus, joined, laser, run, tests, work

module = Path(sys.argv[1])
body = joined(['gd_fields']) + Path("oracle/replay.lsrk").read_text() + Path("oracle/audit.lsrk").read_text()
groups = tests(Path("oracle/vectors.txt").read_text())
source = body + ''.join(groups.values())
affected = set(re.findall(r'^(?:pub )?(?:fn|const) (\w+)', module.read_text(), re.M))
calls = {name:set(re.findall(r'\b\w+\b', text)) for name,text in
         re.findall(r'^(?:pub )?fn (\w+)(.*?)(?=^(?:pub )?fn |\Z)', source, re.M | re.S)}
while True:
    more = {name for name,refs in calls.items() if affected & refs} - affected
    if not more:
        break
    affected.update(more)
entries = sorted(name for name in affected if name.startswith('test_pt_'))
assert entries and any(name.endswith('_0') for name in entries)
checks = ''.join(f'\tif not {name}(): return 0\n' for name in entries)
probe = source + '\npub fn test_pt_audit_all() -> u32:\n' + checks + '\treturn 1\n'
path = work / "probe.lsrk"
selected = focus(probe, 'audit')
print(module, len(entries), flush=True)
if sys.argv[2:] == ["--full"]:
    path.write_text(selected.split('pub fn test_pt_audit_all(')[0])
    assert native_tests(path) == len(entries)
else:
    path.write_text(selected)
    result = run(laser,'run',path,'--entry','test_pt_audit_all')
    assert result.strip() == '1', result
