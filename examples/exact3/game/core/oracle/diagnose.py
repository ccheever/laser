"""Locate production diagnostics within the group's original source."""
import json
from pathlib import Path
import re
import sys

report = Path(sys.argv[1])
try:
    diagnostics = json.loads(report.read_text()).get('entry_diagnostics', [])
except (OSError, ValueError) as error:
    print(f'Cannot read {report}: {error}', file=sys.stderr)
    sys.exit(1)
locations = []
for line in (report.parent / 'locations').read_text().splitlines():
    start, name = line.split(maxsplit=1)
    locations.append((int(start), name))
for item in diagnostics:
    where = item.get('loc', '')
    match = re.match(r'line (\d+):(\d+)', where)
    if match and item.get('file') == 'joined.lsrk':
        row, col = map(int, match.groups())
        for start, name in reversed(locations):
            if start <= row:
                where = f'{name}:{row-start+1}:{col} (joined.lsrk:{row})'
                break
    print(where, item.get('code', ''), item['message'], file=sys.stderr)
print(f'See {report.resolve()} for full verification output.', file=sys.stderr)
