import json
from pathlib import Path
artifacts = [json.loads(row) for row in open("cargo.jsonl")]
for path in sorted({str(Path(f).parent) for a in artifacts for f in a.get("filenames", [])}):
    print("-Ldependency=" + path)
