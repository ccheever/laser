import json
from pathlib import Path
import sys
entries = (json.loads(row) for row in open(sys.argv[1]))
for path in sorted({Path(f).parent for e in entries for f in e.get("filenames", [])}):
    print("-Ldependency=" + str(path))
for e in map(json.loads, open(sys.argv[1])):
    if e.get('reason')=='compiler-artifact' and e.get('target',{}).get('name')=='exact_game_store':
        print('--extern=exact_game_store='+next(f for f in e['filenames'] if f.endswith('.rlib')))
