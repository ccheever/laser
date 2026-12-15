"""Resolve group order and join only production files, without Rust."""
import csv
from collections import Counter
import json
from pathlib import Path
import re
import sys

src = Path(__file__).resolve().parents[1]
with (src/"GROUPS.tsv").open() as f:
    groups = list(csv.DictReader(f, delimiter="\t"))
owned = [name for row in groups for name in row["paths"].split(",")]
with (src/"coverage.csv").open() as f:
    assert Counter(owned)==Counter(row["rust_path"] for row in csv.DictReader(f))
assert len(owned)==len(set(owned))==93
out = Path(sys.argv[1])
files = [src/"vendor/base"/name for name in ("text.lsrk","number.lsrk")]
files.append(src/"shared.lsrk")
seen = set()
landed = []
for row in groups:
    name = row["group"]
    assert re.fullmatch(r"[a-z0-9_]+",name) and name not in seen
    assert row["needs"]=="-" or set(row["needs"].split(","))<=seen
    seen.add(name)
    if len(sys.argv)>2 and name not in sys.argv[2:]:
        continue
    group = src/name
    if not group.is_dir():
        continue
    manifest = group/"sources.txt"
    if manifest.is_file():
        paths = [group/s.strip() for s in manifest.read_text().splitlines()
                 if s.strip() and not s.lstrip().startswith("#")]
    else:
        paths = sorted(p for p in group.glob("*.lsrk") if p.stem not in ("test","tests"))
    for path in paths:
        assert path.resolve().is_relative_to(group) and path.suffix==".lsrk" and path.is_file(),path
        files.append(path)
    if paths or (group/"check.sh").exists():
        landed.append(name)
    if name=="lex":
        lex_count = len(files)
assert len(files)==len(set(files))
def join(paths):
    parts = []
    for path in paths:
        parts.append(''.join(re.sub('^\t+',lambda m:'  '*len(m[0]),s)
                             for s in path.read_text().splitlines(keepends=True)).rstrip('\n')+'\n')
    return ''.join(parts)
joined = join(files)
names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',joined,re.M)
duplicates = [name for name,n in Counter(names).items() if n>1]
assert not duplicates, duplicates
(out/"joined.lsrk").write_text(joined)
(out/"syntax.lsrk").write_text(join(files[:lex_count]))
(out/"groups.txt").write_text(''.join(g+'\n' for g in landed))
(out/"joined.json").write_text(json.dumps([str(p.relative_to(src)) for p in files]))
print("Joined",len(files),"sources in",", ".join(landed))
