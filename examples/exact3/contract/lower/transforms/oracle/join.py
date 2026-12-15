"""Join once, or print only this group's production files."""
from pathlib import Path
import runpy, sys, os
root = Path(__file__).resolve().parents[1]
lower = Path(os.environ.get('CL_LOWER',root.parent)).resolve()
lead = runpy.run_path(lower/'oracle/join.py')
vendor = root/'vendor/base'
base = ['fields','text','checksum','radix','cursor',*(root/'base.txt').read_text().split()]

def snapshots():
    directory = lower.parents[1]/'base/snapshot'
    published = sorted((p for p in directory.iterdir() if p.name.isdigit()),reverse=True)
    found = {}
    for path in sorted(vendor.rglob('*.lsrk')):
        name = path.relative_to(vendor)
        data = path.read_bytes()
        match = next((p.name for p in published if (p/name).is_file()
                      and (p/name).read_bytes()==data),None)
        print(f'vendor/base/{name} matches snapshot {match or "NONE"}',flush=True)
        if not match:
            raise ValueError(f'Unpublished base file: {name}')
        found[str(name)] = match
    assert set(found)=={f'{part}.lsrk' for part in base}, 'base manifest drift'
    return found

def body():
    return '\n'.join(lead['joined'](root / p) for p in (root/'sources.txt').read_text().split())

def stage(path):
    (path/'types.lsrk').write_bytes((lower/'types.lsrk').read_bytes())

def joined():
    # Keep PLAN order, using our published base revision in place of
    # the parent vendor directory. The aggregate still loads base once.
    read=lead['joined']
    parts=[read(vendor/(p+'.lsrk')).expandtabs(2) for p in base]
    parts.extend(read(lower/'vendor/contract/syntax'/(p+'.lsrk')).expandtabs(2)
                 for p in lead['syntax_parts'])
    parts.extend([read(lower/'types.lsrk'),lead['library'](body_only=True)])
    parts.extend(read(lower/'tags'/p) for p in (lower/'tags/sources.txt').read_text().split())
    return lead['import_records']('\n'.join(parts+[body()]))

if __name__ == '__main__':
    print(body() if sys.argv[1:]==['--body'] else joined())
