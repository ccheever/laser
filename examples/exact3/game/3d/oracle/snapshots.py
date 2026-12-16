"""Check unmodified base copies, including in isolated group builds."""
from pathlib import Path
from hashlib import sha256
import os

def compare():
    directory=Path(os.environ.get('G3_PUBLISHED_BASE','../../base/snapshot')).resolve()
    manifest=Path('vendor/base-snapshots.sha256')
    sources=sorted(Path('vendor/base').rglob('*.lsrk'))
    assert sources
    if directory.is_dir():
        versions=sorted((p for p in directory.iterdir() if p.is_dir() and p.name.isdigit()),
                        key=lambda p:int(p.name))
        assert versions, directory
        newest=versions[-1].name
        published={f'{v.name}/{p.name}':sha256((v/p.name).read_bytes()).hexdigest()
                   for v in versions for p in sources if (v/p.name).is_file()}
        os.environ['G3_PUBLISHED_BASE']=str(directory)
    else:
        # A mutation sampler copies just this crate. Its offline index
        # contains the digests of the published files, not the candidate.
        published={name:digest for digest,name in (l.split() for l in manifest.read_text().splitlines())}
        newest=max((name.split('/')[0] for name in published),key=int)
    results={}
    for p in sources:
        digest=sha256(p.read_bytes()).hexdigest()
        found=[name.split('/')[0] for name,value in published.items() if name.endswith('/'+p.name) and value==digest]
        print(f'{p} matches base snapshots {", ".join(found) or "none"}',flush=True)
        assert newest in found,(p,newest,found)
        results[str(p)]=found
    return results
