"""Resolve group order and join only production files, without Rust."""
import csv
import json
from pathlib import Path
import re
import sys

src = Path(__file__).resolve().parents[1]
with (src/"GROUPS.tsv").open() as f:
    groups = list(csv.DictReader(f, delimiter="\t"))
owned = [name for row in groups for name in row["paths"].split(",")]
assert len(owned)==len(set(owned))==93
out = Path(sys.argv[1])
# R6 gives each row one writer. A group can still be waiting for its
# first merge. Keep those paths in the inventory without claiming work.
lead = {"lex","cursor"}
owners = {path:g["group"] for g in groups for path in g["paths"].split(",")}
claims = {}
for group in [".",*(g["group"] for g in groups if g["group"] not in lead)]:
    ledger = src/group/"coverage.csv"
    wanted = {p for p,g in owners.items() if (g in lead if group=="." else g==group)}
    if group!="." and not ledger.exists():
        continue
    with ledger.open(newline="") as f:
        for claim in csv.DictReader(f):
            path = claim["rust_path"]
            if path not in wanted:
                # The initial decl ledger also listed inline/routes.rs.
                # Never credit a foreign row, even before its owner lands.
                if path in owners and claim["rung"]=="0" and claim["status"]=="untouched":
                    print(f"{group}: ignoring unowned placeholder {path}",file=sys.stderr)
                    continue
                raise SystemExit(f"{ledger}: unassigned path {path}")
            assert path not in claims, f"duplicate row for {path}"
            if path=="contract/syntax/src/scope/motion.rs":
                # Standalone scope keeps its own mutation inputs. The crate
                # consumes the published module at the same ABI boundary.
                claim["k_paths"]=claim["k_paths"].replace("scope/slots.lsrk","shared/motion_slots.lsrk")
            claims[path] = claim
    assert wanted<=claims.keys(), (group, wanted-claims.keys())
assert set(claims)<=owners.keys()
(out/"claims.json").write_text(json.dumps(claims,sort_keys=True))
files = [src/"vendor/base"/name for name in ("fields.lsrk","text.lsrk","radix.lsrk","number.lsrk")]
files.append(src/"shared.lsrk")
seen = set()
landed = []
modules = []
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
    if name=="cursor":
        modules=[src/"shared"/line for line in (src/"shared/sources.txt").read_text().splitlines() if line]
        files.extend(modules)
    if name=="inline" and not re.search(r"^fn cs_norm_row7\(", (src/"normalize/objects.lsrk").read_text(), re.M):
        files.append(src/"shared/inline_rows.lsrk")
    manifest = group/"sources.txt"
    if manifest.is_file():
        paths = [group/s.strip() for s in manifest.read_text().splitlines()
                 if s.strip() and not s.lstrip().startswith("#")]
    else:
        paths = sorted(p for p in group.glob("*.lsrk") if p.stem not in ("test","tests"))
    # A merge can carry a new implementation and its coverage row
    # before the manifest update. Retain the declared order and include
    # only additional production files explicitly owned by this group.
    for rust_path in row["paths"].split(","):
        claim = claims.get(rust_path)
        if not claim or claim["rung"]=="0":
            continue
        for item in claim["k_paths"].split():
            path = src/item
            # This bridge consumes the full parser and is linked last.
            if path==src/"cursor/assembly.lsrk":
                continue
            if path.parent!=group or path.suffix!=".lsrk" or path.stem in ("test","tests"):
                continue
            if path not in paths:
                print(f"{name}: adding {path.name} from coverage.csv, missing in sources.txt",file=sys.stderr)
                paths.append(path)
    for path in paths:
        assert path.resolve().is_relative_to(group) and path.suffix==".lsrk" and path.is_file(),path
        if path==src/"scope/slots.lsrk":
            path=src/"shared/motion_slots.lsrk"
            modules.append(path)
        files.append(path)
    if paths or (group/"check.sh").exists():
        landed.append(name)
    if name=="lex":
        lex_count = len(files)
if len(sys.argv)==2 and {"tree","cursor","expr","decl","view"}<=set(landed):
    files.append(src/"cursor/assembly.lsrk")
    modules.append(src/"shared/document.lsrk")
    files.extend([modules[-1],src/"cursor/inspection.lsrk"])
assert len(files)==len(set(files))
def join(paths):
    parts = []
    for path in paths:
        source = path.read_text()
        if path==src/"tree/schema.lsrk" and "inline" in landed:
            # Standalone tree checks retain the tree owner's original tables.
            sys.path.insert(0, str(src/"shared"))
            try:
                from expansion_schema import extend
                source = extend(source)
            finally:
                sys.path.pop(0)
        # A K arena can cross a module call, never a Wasm host call.
        # In a flattened test entry those helpers must remain private.
        if path in modules:
            source=source.replace("pub fn ", "fn ")
        if path==src/"vendor/base/fields.lsrk":
            source = source.replace("pub record ", "record ")
        if path==src/"vendor/base/number.lsrk":
            # The standalone replay preserves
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

# Compiler 335a4d45 supports an imported record on both targets. Keep
# the single-file form for mutation and standalone tests, which cut out
# individual declarations and need local access to the full schema.
def graph(code):
    fields = {}
    types = {}
    def move(match):
        name,body=match.groups()
        types[name]=set(re.findall(r'^  \w+: (\w+)',body,re.M))
        assert types[name],name
        fields[name]="pub "+match[0]
        return ""
    # Only the lead's numbered schema can be split this way. Preserve
    # every comment, type ID, name and field in the generated sibling.
    schema=(src/"shared.lsrk").read_text()
    local=re.sub(r'^record (\w+):  // type \d+\n((?:  .*\n)+)',move,schema,flags=re.M)
    assert code.count(schema)==1 and fields
    body=code.replace(schema,local)
    tokens=set(re.findall(r'\b\w+\b',re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*','',body)))
    # A nested type must be imported from its own defining module too.
    needed=tokens & fields.keys()
    while True:
        extra={t for name in needed for t in types[name] if t in fields}-needed
        if not extra: break
        needed.update(extra)
    used=[name for name in fields if name in needed]
    assert used
    (out/"syntax_fields.lsrk").write_text("\n".join(fields.values()))
    header='from "syntax_fields.lsrk" import '+', '.join(used)+'\n'
    for module in modules:
        source=module.read_text()
        inline=join([module])
        assert body.count(inline)==1
        body=body.replace(inline,"")
        (out/module.name).write_text(source)
        exports=re.findall(r"^pub record (\w+)",source,re.M)
        if module.name=="motion_slots.lsrk":
            # Scope uses packed state keys, without passing a typed record.
            exports=[]
        if module.name=="document.lsrk":
            exports=[name for name in exports if name in {
                "CsAstLease","CsAstEntry","CsAstEdge","CsAstSpan","CsAttrView","CsVisitStep","CsFileVisit"}]
        # Import operations called by the entry. Sibling-only helpers
        # stay public to independent consumers and module tests.
        names=re.findall(r"^pub fn (\w+)",source,re.M)
        exports.extend(name for name in names if re.search(r"\b"+name+r"\(",body))
        assert exports and module.parent==src/"shared"
        header+=f'from "{module.name}" import '+', '.join(exports)+'\n'
    (out/"graph.lsrk").write_text(header+body)
    print(f"Imported {len(used)} of {len(fields)} public syntax records")
graph(joined)
