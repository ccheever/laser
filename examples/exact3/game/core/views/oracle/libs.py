import json, sys
from pathlib import Path
artifacts = [json.loads(row) for row in open(sys.argv[1])]
dirs = {str(Path(f).parent) for a in artifacts for f in a.get("filenames", [])}
for path in sorted(dirs):
    print("-Ldependency=" + path)
