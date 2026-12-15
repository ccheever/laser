import json
from pathlib import Path
import sys

artifacts = map(json.loads, open(sys.argv[1]))
for folder in sorted({Path(f).parent for a in artifacts for f in a.get('filenames', [])}):
    print('-Ldependency=' + str(folder))
