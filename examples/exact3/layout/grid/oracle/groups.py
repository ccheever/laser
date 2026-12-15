"""Check staged native imports and assemble the production graph exactly once."""
import csv
import hashlib
import json
import re
import shutil
import subprocess
from collections import Counter
from pathlib import Path

schema = Path('shared.lsrk')
freeze = '2418181e227169eeb6c65b91754d896c1c0091a614f39d72a6ab599c8c29a25c'

def inventory(rust=None):
    groups = []
    files = []
    with open('GROUPS.tsv') as f:
        for row in csv.DictReader(f, delimiter='\t'):
            name = row['group']
            assert re.fullmatch(r'[a-z0-9_]+', name) and name not in groups
            assert set(row['needs'].split(',')) <= set(groups) | {'-'}, name
            assert row['ready'] in ('yes','no') and row['state'] in ('done','lead','open','staffed')
            groups.append(name)
            files.extend(row['paths'].split(','))
    assert len(files) == len(set(files)) == 22
    with open('coverage.csv') as f:
        assert sorted(files)==sorted(row['rust_path'] for row in csv.DictReader(f))
    # oracle and vendor are shared build inputs, not solver groups.
    extra = sorted(d.name for d in Path('.').iterdir()
                   if d.is_dir() and d.name not in ('oracle','vendor') and d.name not in groups
                   and ((d/'check.sh').exists() or (d/'SOURCES').exists() or any(d.glob('*.lsrk'))))
    assert not extra, 'missing GROUPS.tsv rows: '+', '.join(extra)
    if rust:
        assert sorted(files) == sorted(str(p.relative_to(rust)) for p in (rust/'layout/grid').rglob('*.rs'))
    return [Path(g) for g in groups if g != 'names' and Path(g).is_dir()]

def imports(run, laser, work):
    assert hashlib.sha256(schema.read_bytes()).hexdigest() == freeze
    shutil.copy(schema, work)
    records = re.findall(r'^pub record (\w+):\n((?:\t.*\n)+)', schema.read_text(), re.M)
    assert len(records) == 30
    code = ['from "shared.lsrk" import ' + ', '.join(n for n,_ in records)]
    count = 0
    for name, block in records:
        fields = re.findall(r'^\t(\w+): (u8|u32|u64|i32|i64)$', block, re.M)
        assert len(fields) == len(block.splitlines()), name
        count += len(fields)
        args = [(f, -i if t.startswith('i') else i) for i,(f,t) in enumerate(fields,1)]
        code.append('pub fn test_gd_import_'+name+'() -> bool:')
        code.append('\tlet x='+name+'('+', '.join(f'{k}: {v}' for k,v in args)+')')
        code.extend(f'\tif x.{k}!={v}: return false' for k,v in args)
        code.append('\treturn true')
    src = work/'records.lsrk'
    src.write_text('\n'.join(code)+'\n')
    proof = json.loads(run(laser,'test',src,'--json'))
    assert proof['ok'] and proof['passed'] == len(records)
    print('Imported',len(records),'records and read',count,'fields',flush=True)
    return dict(records=len(records),fields=count,arms=proof['arms'],sha256=freeze)

def sources(groups):
    files = []
    for group in groups:
        manifest = group/'SOURCES'
        if manifest.exists():
            for line in manifest.read_text().splitlines():
                path = line.strip()
                if path and not path.startswith('#'):
                    file = group/path
                    assert file.resolve().is_relative_to(group.resolve()) and file.suffix == '.lsrk'
                    files.append(file)
        else:
            files.extend(sorted(group.glob('*.lsrk')))
    assert len(set(files))==len(files), 'duplicate path in a SOURCES file'
    return files

def audit_join(text):
    # The pinned compiler can silently return zero for missing calls.
    # Strip comments and byte strings before collecting grid and dependency calls.
    code=re.sub(r'//[^\n]*|b?"(?:\\.|[^"\\])*"', '', text)
    declarations=Counter(re.findall(r"(?m)^(?:pub )?(?:fn|record|sum|const|owner) +(\w+)",code))
    duplicates=sorted(name for name,n in declarations.items() if n>1)
    assert not duplicates, 'duplicate declarations in grid join: '+', '.join(duplicates)
    calls=set(re.findall(r'\b((?:gd|la|lu|base)_\w+)\s*\(',code))
    functions=set(re.findall(r'\bfn\s+(\w+)\s*\(',code))
    missing=sorted(calls-functions)
    assert not missing, 'unresolved calls in grid join: '+', '.join(missing)

def production(groups, names, distribution=True):
    files = [Path("vendor/layout/api/shared.lsrk")]
    files += [Path("vendor/layout/unit", name+".lsrk") for name in ("types","lib")]
    if distribution:
        files.append(Path("vendor/layout/unit/distribution.lsrk"))
    files += [Path("vendor/layout/api/core", name+".lsrk") for name in ("types","ratio","host","budget")]
    files.append(Path("vendor/layout/api/lengths/percentage.lsrk"))
    text = "\n".join(f.read_text() for f in files)+"\n"+names
    for file in sources(groups):
        text += '\n'+re.sub(r'(?m)^from "[^"]+" import [^\n]+$', '', file.read_text())
    audit_join(text)
    return text

def joined(run, laser, work, groups, names):
    src=work/"joined.lsrk"
    src.write_text(production(groups,names))
    proof=json.loads(run(laser,"build",src,"--lean","--release","--static-lib",work/"libjoined.a","--json"))
    assert proof["verification_mode"]=="lean4"
    assert proof["ok"] and (work/"libjoined.a").stat().st_size > 0
    stats=dict(sources=list(map(str,sources(groups))),approved=proof["lean_approved"],
               residual=proof["lean_total"]-proof["lean_approved"],sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    print('Grid join',stats,flush=True)
    return stats

def checks(groups):
    results = {}
    for group in groups:
        script = group/'check.sh'
        if script.exists():
            print('Running',script,flush=True)
            results[str(group)] = subprocess.run(['bash','./check.sh'],cwd=group).returncode
        else:
            print('Awaiting',script,flush=True)
    return results
