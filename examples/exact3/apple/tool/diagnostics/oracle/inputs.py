"""Select the pinned test's argv literals. The arrays of expected option names
in the first loop aren't commands."""
import json
import re

def commands(src):
    text = (src/"main_tests.rs").read_text().split("#[cfg(windows)]")[0]
    rows = []
    for m in re.finditer(r'\[\s*(?:"(?:[^"\\]|\\.)*"\s*,?\s*)*\]', text):
        if m.start() and text[m.start()-1] != '&' and not m[0].startswith('["build",'):
            continue
        row = json.loads(re.sub(r',\s*\]',']',m[0]))
        rows.append(row)
    if len(rows) != 31:
        raise ValueError(rows)
    return rows
