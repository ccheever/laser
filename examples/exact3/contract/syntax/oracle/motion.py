"""Use the exact dependency artifact identified by this Cargo invocation."""
import json
import sys
from pathlib import Path

matches=set()
for line in Path(sys.argv[1]).read_text().splitlines():
    obj=json.loads(line)
    if obj["reason"]=="compiler-artifact" and obj["target"]["name"]=="exact_motion":
        matches.update(path for path in obj["filenames"] if path.endswith(".rlib"))
assert len(matches)==1,matches
path=Path(matches.pop())
assert path.is_file(),path
print(path)
