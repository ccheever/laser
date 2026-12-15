"""Match the unmodified test inventory to successful calls recorded by check.sh."""
import json
import os
import re
import sys
from pathlib import Path

root = Path(os.environ.get('RUST_TREE') or os.environ['EXACT3_BASE'])
runtime = json.loads(Path(sys.argv[1] if len(sys.argv)>1 else 'evidence.json').read_text())['runtime']
entries = {}
for path in sorted((root / 'game/replay/tests').rglob('*.rs')):
    source = path.read_text()
    names = re.findall(r'#\[test\]\s*(?:#\[.*?\]\s*)*fn\s+(\w+)', source)
    assert len(names) == source.count('#[test]'), path
    for name in names:
        assert name not in entries
        entries[name] = str(path.relative_to(root))

print('source\tcase\trelease_entries\tdebug_entries\ttwo_contacts_entries')
seen = set()
profiles = {}
for profile in ('release', 'debug', 'two_contacts'):
    calls = runtime[profile]['replay_tests']
    profiles[profile] = {}
    for test, exports in calls.items():
        name = test.split('::')[-1].split(' - ')[0]
        if name in entries:
            assert name not in profiles[profile]
            profiles[profile][name] = len(exports)
            seen.add(name)
assert seen == set(entries), sorted(set(entries) - seen)
for name, source in entries.items():
    print(source, name, *(calls.get(name, '-') for calls in profiles.values()), sep='\t')
