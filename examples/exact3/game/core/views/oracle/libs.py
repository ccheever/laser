import json, sys
from pathlib import Path
artifacts = [json.loads(row) for row in open(sys.argv[1])]
dirs = {str(Path(f).parent) for a in artifacts for f in a.get("filenames", [])}
for path in sorted(dirs):
    print("-Ldependency=" + path)
for a in artifacts:
    if a.get('target',{}).get('name')=='exact_game_store':
        print('--extern')
        print('exact_game_store='+next(p for p in a['filenames'] if p.endswith('.rlib')))
