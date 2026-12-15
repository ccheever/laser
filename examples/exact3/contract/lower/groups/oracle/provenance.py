"""Validate the source list, coverage assignments and the base used by this join."""
from pathlib import Path
import csv

def sources(src,lead):
    files=(src/'sources.txt').read_text().splitlines()
    assert len(files)==len(set(files))
    copies=[p for p in files if p.startswith('vendor/')]
    for name in copies:
        if name.startswith('vendor/base/'):continue
        assert (src/name).read_bytes()==(lead/name).read_bytes(),name
    root=lead.parents[1]/'base/snapshot'
    versions=sorted(p for p in root.glob('[0-9][0-9][0-9]') if p.is_dir())
    assert versions,root
    modules={'fields','text','checksum','radix','cursor','number','table','libm/remainder'}
    modules.update(name[len('vendor/base/'):-5] for name in copies if name.startswith('vendor/base/'))
    matched={}
    for name in sorted(modules):
        relative=Path(name+'.lsrk')
        path='vendor/base/'+str(relative)
        data=((src if path in copies else lead)/path).read_bytes()
        latest=next((v.name for v in reversed(versions)
                     if (v/relative).is_file() and (v/relative).read_bytes()==data),None)
        print('base',name,latest or 'unpublished',flush=True)
        assert latest==versions[-1].name,(name,latest)
        matched[name]=latest
    return dict(base=matched,vendor_copies=len(copies),implementation_files=len(files)-len(copies))

def coverage(src,root):
    records=list(csv.DictReader((src/'coverage.csv').open()))
    files={r['rust_path'] for r in records}
    assert len(files)==len(records)
    plan=next(row for row in csv.reader((src.parent/'GROUPS.tsv').open(),delimiter='\t') if row[0]=='groups')
    assert files==set(plan[1].split(','))
    for ledger in [src.parent/'coverage.csv',*src.parent.glob('*/coverage.csv')]:
        if ledger.parent==src or not ledger.exists():continue
        other={r['rust_path'] for r in csv.DictReader(ledger.open())}
        assert not files&other,(ledger,files&other)
    total=0
    for row in records:
        path=row['rust_path']
        lines=(root/path).read_bytes().count(b'\n')
        assert lines==int(row['rust_lines']),path
        assert row['kind']=='src' and row['status']=='complete' and row['rung']=='3'
        assert all((src/p).is_file() for p in row['k_paths'].split())
        total+=lines
    return dict(files=len(files),rust_lines=total)
