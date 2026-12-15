import json
from pathlib import Path
import sys
entries = (json.loads(row) for row in open(sys.argv[1]))
for path in sorted({Path(f).parent for e in entries for f in e.get("filenames", [])}):
    print("-Ldependency=" + str(path))
