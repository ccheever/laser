"""Join the full local library and its reachable vendor definitions."""
from pathlib import Path
import re

external = set("""
base_encode64 gr_search gr_search_at gr_answer gr_refusal
idp_index idp_size idp_validate idp_pick idp_rasterize_geometry_id
""".split())

def joined(extra=(), replacements=None):
    sources = replacements or {}
    paths=Path('modules').read_text().split()
    # Resolve each nominal import against its original sibling before
    # flattening the modules. Never attach it to the preceding definition.
    chunks=[]
    for f in map(Path,paths):
        def resolve(match):
            dep=f.with_name(match[1])
            assert str(dep) in paths, (f,dep)
            text=sources.get(dep,dep).read_text()
            for symbol in match[2].split(', '):
                assert re.search(r'(?m)^pub record '+symbol+r':',text), (dep,symbol)
            return ''
        chunks.append(re.sub(r'(?m)^from "([a-z_]+\.lsrk)" import ([\w, ]+)$',
                             resolve,sources.get(f,f).read_text()))
    src='\n'.join(chunks)
    src = src.replace('pub record ', 'record ')
    result = {}
    roots = set(external).union(extra)
    # Keep export markers on their definitions during selection.
    pieces = re.split(r'(?m)(?=^(?:@export_abi )?(?:pub )?(?:fn|record|sum|const) \w+)', src.replace('@export_abi\n','@export_abi '))
    for piece in pieces:
        m = re.match(r'(?:@export_abi )?(?:pub )?(?:fn|record|sum|const) (\w+)', piece)
        if not m:
            continue
        name = m[1]
        assert name not in result, name
        result[name] = piece.replace('@export_abi ','@export_abi\n')
        if name.startswith(('pt_', 'PT_', 'Pt')):
            roots.add(name)
    assert external <= result.keys()
    active = set()
    while roots:
        name = roots.pop()
        if name not in active:
            active.add(name)
            roots.update(set(re.findall(r'\b\w+\b',result[name])) & result.keys() - active)
    return ''.join(v for k,v in result.items() if k in active)

def verify_vendor():
    """Check all local copies, with a frozen digest list for isolated crate copies."""
    import hashlib
    rows = Path("oracle/vendor.tsv").read_text().splitlines()
    manifest = {Path(p):(version, digest) for p, version, digest in
                (line.split("\t") for line in rows)}
    files = {f for f in Path("vendor").rglob("*") if f.is_file()}
    assert files and files==set(manifest) and len(rows)==len(files)
    snapshots = sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))
    matched = {}
    changed = {}
    modules = set(map(Path,Path("modules").read_text().split()))
    for f, (version,digest) in manifest.items():
        data = f.read_bytes()
        assert hashlib.sha256(data).hexdigest()==digest, f"edited vendor file {f}"
        dep = f.parts[1]
        relative = f.relative_to(Path("vendor")/dep)
        if dep=="base":
            choices = [d.name for d in snapshots if (d/relative).is_file()
                       and (d/relative).read_bytes()==data]
            if snapshots:
                assert choices and choices[-1]==snapshots[-1].name, (f, choices, version)
                version=choices[-1]
            matched[str(relative)] = version
            print(f"{f} = base snapshot {version}",flush=True)
        elif snapshots:
            sibling=Path("..")/dep/relative
            if f in modules and (not sibling.is_file() or sibling.read_bytes()!=data):
                changed[f]=sibling
    # Sibling ports evolve independently. Verify the entire shipped program
    # and the guard join if a source changes, including transitive callees.
    if changed:
        for extra in ((), ("gd_fields",)):
            assert joined(extra)==joined(extra,changed), ("changed game definitions",sorted(changed))
    return dict(base=matched,files=len(files),published_sources=bool(snapshots),
                manifest_sha256=hashlib.sha256(Path("oracle/vendor.tsv").read_bytes()).hexdigest())
