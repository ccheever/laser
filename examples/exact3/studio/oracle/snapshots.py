"""Check shared source before joining. A copied mutation directory has
only Studio, so freeze the hashes as well as checking the published tree."""
from pathlib import Path
import hashlib, os

def check(copy_only):
    vendor=Path('vendor/base')
    number=(vendor/'SNAPSHOT').read_text().strip()
    root=Path(os.environ.get('STUDIO_BASE_SNAPSHOTS','../base/snapshot'))
    files=sorted(vendor.rglob('*.lsrk'))
    index=dict(line.split() for line in Path('oracle/base.sha256').read_text().splitlines())
    assert set(index)=={str(file.relative_to(vendor)) for file in files}
    records={}
    copies=sorted(p for p in root.glob('[0-9][0-9][0-9]') if p.is_dir())
    if not copies and not copy_only:
        raise RuntimeError('Need the published base snapshots in the Exact3 checkout')
    if copies and number!=copies[-1].name:
        raise RuntimeError(f'Outdated Studio base {number}, latest is {copies[-1].name}')
    for file in files:
        name=str(file.relative_to(vendor))
        contents=file.read_bytes()
        digest=hashlib.sha256(contents).hexdigest()
        found=[p.name for p in copies if (p/name).is_file() and (p/name).read_bytes()==contents]
        if digest!=index[name] or (copies and number not in found):
            raise RuntimeError(f'{file} does not match published snapshot {number}, matches {found}')
        records[name]={'snapshot':number,'sha256':digest}
        print(f'{file} = base {number}'+(' (pinned digest)' if not copies else ''),flush=True)
    return records
