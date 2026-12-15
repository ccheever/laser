"""Locate production diagnostics within the group's original source."""
import json
from pathlib import Path
import re
import sys

report = Path(sys.argv[1])
try:
    result = json.loads(report.read_text())
    diagnostics = result.get('entry_diagnostics', [])
except (OSError, ValueError) as error:
    print(f'Cannot read {report}: {error}', file=sys.stderr)
    sys.exit(1)
locations = []
for line in (report.parent / 'locations').read_text().splitlines():
    start, name = line.split(maxsplit=1)
    locations.append((int(start), name))


def source(row, col):
    for start, name in reversed(locations):
        if start <= row:
            return f'{name}:{row-start+1}:{col} (joined.lsrk:{row})'
    return f'joined.lsrk:{row}:{col}'


for item in diagnostics:
    where = item.get('loc', '')
    match = re.match(r'line (\d+):(\d+)', where)
    if match and item.get('file') == 'joined.lsrk':
        row, col = map(int, match.groups())
        where = source(row, col)
    print(where, item.get('code', ''), item['message'], file=sys.stderr)
# Lean failures may have no entry diagnostics. Index the source
# declaration as well as printing the exact verifier error.
details = result.get('certification_details', [])
for i, error in enumerate(result.get('certification_errors', [])):
    detail = details[i] if i < len(details) else {}
    row = detail.get('k_declaration_line')
    where = source(row, 1) if row else ''
    print(where, detail.get('display_name', ''), error, file=sys.stderr)
print(f'See {report.resolve()} for full verification output.', file=sys.stderr)
