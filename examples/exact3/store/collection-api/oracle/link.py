"""Use only libraries reported by this reference build, including their metadata."""
import json, os, subprocess, sys
from pathlib import Path
s=Path(os.environ['S'])
libraries={}
dirs=set()
for line in (s/os.getenv('CA_ARTIFACTS','artifacts.jsonl')).read_text().splitlines():
    entry=json.loads(line)
    if entry['reason']!='compiler-artifact': continue
    for name in entry['filenames']:
        path=Path(name)
        if path.suffix not in ('.rlib','.rmeta'): continue
        dirs.add(path.parent)
        libraries.setdefault(entry['target']['name'],set()).add(path)
args=['rustc','-O','--edition','2021']
for directory in sorted(dirs): args.extend(['-L','dependency='+str(directory)])
for name in (['exact_collection_api','exact_store_api'] if 'CA_ARTIFACTS' in os.environ else ['exact_collection_api','exact_collection','exact_store_api','exact_store_memory','sha2']):
    files=sorted(libraries[name])
    assert sum(p.suffix=='.rlib' for p in files)==1,files
    for path in files: args.extend(['--extern',name+'='+str(path)])
subprocess.run(args+sys.argv[1:],check=True)
