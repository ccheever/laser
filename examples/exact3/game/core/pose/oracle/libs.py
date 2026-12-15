import json, sys
from pathlib import Path
for directory in sorted({Path(f).parent for line in open(sys.argv[1]) for f in json.loads(line).get('filenames',[])}):
    print('-Ldependency='+str(directory))
