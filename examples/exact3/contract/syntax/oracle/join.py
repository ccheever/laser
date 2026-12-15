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
files = [src/"vendor/base"/name for name in ("fields.lsrk","text.lsrk","radix.lsrk","number.lsrk")]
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
    # A merge can carry a new implementation and its coverage row
    # before the manifest update. Retain the declared order and include
    # only additional production files explicitly owned by this group.
    ledger = group/"coverage.csv"
    if ledger.exists():
        with ledger.open(newline="") as f:
            for claim in csv.DictReader(f):
                if claim["rust_path"] not in row["paths"].split(",") or claim["rung"]=="0":
                    continue
                for item in claim["k_paths"].split():
                    path = src/item
                    if path.parent!=group or path.suffix!=".lsrk" or path.stem in ("test","tests"):
                        continue
                    if path not in paths:
                        print(f"{name}: adding {path.name} from coverage.csv, missing in sources.txt",file=sys.stderr)
                        paths.append(path)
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
        source = path.read_text()
        if path==src/"vendor/base/fields.lsrk":
            source = source.replace("pub record ", "record ")
        if path==src/"vendor/base/number.lsrk":
            # Both target builds require a standalone module. Preserve
            # the declarations in fields.lsrk and omit only their import.
            line,source = source.split("\n",1)
            assert line=='from "fields.lsrk" import base_Decimal, base_Width'
        parts.append(''.join(re.sub('^\t+',lambda m:'  '*len(m[0]),s)
                             for s in source.splitlines(keepends=True)).rstrip('\n')+'\n')
    return ''.join(parts)
joined = join(files)
# Unresolved functions can silently return zero. Reject a missing
# group call up front, with an actionable location in the original file.
definitions = {}
calls = {}
for path in files:
    for number,line in enumerate(path.read_text().splitlines(),1):
        site = f"{path.relative_to(src)}:{number}"
        code = re.sub(r'b"(?:[^"\\]|\\.)*"|//.*', '', line)
        m = re.match(r'^(?:pub )?(?:fn|const|record|sum|owner)\s+(\w+)',code)
        if m:
            name = m[1]
            if name in definitions:
                raise SystemExit(f"{site}: {name} already declared at {definitions[name]}")
            definitions[name] = site
            code = code[m.end():]
        for call in re.findall(r'\b(cs_\w+)\s*\(',code):
            calls.setdefault(call,site)
missing = [f"{site}: unresolved call to {name}" for name,site in calls.items() if name not in definitions]
if missing:
    raise SystemExit('\n'.join(missing))
print(len(definitions),"unique declarations,",len(calls),"resolved cs_ names")
(out/"joined.lsrk").write_text(joined)
(out/"syntax.lsrk").write_text(join(files[:lex_count]))
(out/"groups.txt").write_text(''.join(g+'\n' for g in landed))
(out/"joined.json").write_text(json.dumps([str(p.relative_to(src)) for p in files]))
print("Joined",len(files),"sources in",", ".join(landed))
