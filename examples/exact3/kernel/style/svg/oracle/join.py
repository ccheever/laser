"""Stage the lead's published imports without changing the shared checkout."""
import csv, os, shutil, subprocess, sys
from pathlib import Path

modules = 'paint geometry effect_link validation insets projection calculation'.split()

def stage(work):
    root=work/'style-source'
    if root.exists(): shutil.rmtree(root)
    shutil.copytree(Path.cwd(),root,ignore=shutil.ignore_patterns('__pycache__','.git','target'))
    storage=root/'storage/coverage.csv'
    if storage.is_file() and len(storage.read_text().splitlines())==1:
        with (root/'GROUPS.tsv').open() as f:
            paths=next(r for r in csv.DictReader(f,delimiter='\t') if r['group']=='storage')['paths'].split(',')
        with (root/'coverage.csv').open() as f:
            rows=csv.DictReader(f)
            chosen=[r for r in rows if r['rust_path'] in paths]
        assert sorted(r['rust_path'] for r in chosen)==sorted(paths)
        with storage.open('w') as f:
            writer=csv.DictWriter(f,fieldnames=rows.fieldnames)
            writer.writeheader()
            writer.writerows(chosen)
        print('Staged',len(chosen),'storage rows from aggregate ledger',flush=True)
    return root

def prepare(work,check):
    from focus import decl
    import re
    root=stage(work)
    original=Path.cwd()
    try:
        os.chdir(root)
        body=check.production(check.prepare(work,{},False))
        check.declared(body)
    finally:
        os.chdir(original)
    api=work/'api.lsrk'
    check.run(sys.executable,'-B',root/'shared/vendor.py',api,*modules)
    # The selector exports only types reachable from these callbacks.
    # Include the missing frozen records by declaration from the same
    # source, avoiding a second conflicting import of the type universe.
    source=api.read_text()
    linked=Path('svg/published.lsrk').read_text()
    names=set(re.findall(r'\bKs\w+',linked))-set(m[1] for m in decl.finditer(source))
    types=Path('shared/types.lsrk').read_text()
    matches=list(decl.finditer(types))
    for i,m in enumerate(matches):
        if m[1] in names:
            source+='\n'+types[m.start():matches[i+1].start() if i+1<len(matches) else len(types)]
            names.remove(m[1])
    assert not names,names
    api.write_text(source)
    (work/'published.lsrk').write_text(linked)
    return body

if __name__=='__main__':
    sys.path.insert(0,str(Path('oracle').resolve()))
    import check
    out=Path(os.environ['CARGO_TARGET_DIR'])/'svg-api'
    (out/'style.lsrk').write_text(prepare(out,check))
