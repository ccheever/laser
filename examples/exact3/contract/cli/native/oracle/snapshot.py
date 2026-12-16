"""Match vendored K by content. Snapshot labels are informational."""
from pathlib import Path
cli=Path(__file__).resolve().parents[2]
snapshots=sorted((s for s in (cli/'../../base/snapshot').iterdir() if s.name.isdigit()),key=lambda s:int(s.name))
base=cli/'vendor/base'
files=list(sorted(base.rglob('*.lsrk')))
assert files and snapshots
for f in files:
    name=f.relative_to(base)
    content=f.read_bytes()
    matches=[s.name for s in snapshots if (s/name).is_file() and (s/name).read_bytes()==content]
    print(name,'matches',','.join(matches))
    assert snapshots[-1].name in matches, name
print(len(files),'base files match',snapshots[-1].name)
