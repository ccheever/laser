"""One ordered Base 006 implementation per compilation unit."""
import re

modules='fields text number radix pull ignore json digest'.split()
parts=['vendor/base/'+name for name in modules]

def read(path):
    body=re.sub(r'(?m)^from .* import .*\n','',path.read_text())
    if path.name=='digest.lsrk' and path.parent.name=='base':
        # The published digest uses two spaces per level. K joins use tabs.
        return re.sub(r'(?m)^(?:  )+',lambda m:'\t'*(len(m[0])//2),body)
    return body

def catalog(folder):
    import hashlib
    return {snapshot.name:{p.name:hashlib.sha256(p.read_bytes()).hexdigest()
                           for p in sorted(snapshot.glob('*.lsrk'))}
            for snapshot in sorted(folder.glob('[0-9][0-9][0-9]'))}

def check(src,landed):
    import hashlib
    import json
    from pathlib import Path
    # An archived plan-only checkout has the independently recorded
    # fingerprints. In the full workspace check the published files.
    published=src.parent/'base'/'snapshot'
    stock=catalog(published)
    if not stock:
        stock=json.loads(Path(__file__).with_name('base_hashes.json').read_text())
    latest=max(stock)
    record={}
    for owner in [src]+[src/g for g in landed]:
        for file in sorted((owner/'vendor'/'base').rglob('*.lsrk')):
            sha=hashlib.sha256(file.read_bytes()).hexdigest()
            matches=[n for n,hashes in stock.items() if hashes.get(file.name)==sha]
            rel=str(file.relative_to(src))
            if not matches:
                raise ValueError(f'{rel} matches no published Base snapshot')
            print(rel,'Base',','.join(sorted(matches)),flush=True)
            record[rel]=dict(sha256=sha,snapshots=sorted(matches))
            if owner==src and latest not in matches:
                raise ValueError(f'{rel} needs Base {latest}')
    return record

if __name__=='__main__':
    from pathlib import Path
    import groups
    check(Path(__file__).resolve().parents[1],groups.landed())
