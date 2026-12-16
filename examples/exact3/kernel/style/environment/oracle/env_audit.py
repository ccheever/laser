"""Portable identity, output and timing for the environment overlay."""
import json
import os
import re
import subprocess
import sys


def identify(c, rust=True):
    # A source archive has no .git. Ask the actual compiler for its build.
    version=c.run(c.laser,'--version').strip()
    commit=re.search(r'\bgit=([0-9a-f]{40})\b',version)
    if not commit or commit[1]!=os.environ['K_PIN']:
        raise RuntimeError(f"Expected {os.environ['K_PIN']}, got {version}")
    c.report.update(compiler_pin=commit[1],compiler_version=version)
    if rust:
        rustc=c.run('rustc','--version').strip()
        assert rustc.split()[1]==os.environ['RUSTUP_TOOLCHAIN'] and c.report['rust_pin']
        c.report.update(rustc=rustc,release_lto=os.environ['CARGO_PROFILE_RELEASE_LTO'])
    print(version,flush=True)


def save(c,name):
    path=c.work/name
    path.write_text(json.dumps(c.report,indent=2)+'\n')
    print('Recorded',path,flush=True)


def measure(exe):
    # A direct wait4 can include the Python driver's resident pages on
    # Linux. Use the small external time program from PATH as the parent.
    darwin=sys.platform=='darwin'
    flags=['-l'] if darwin else ['-f','%M']
    result=subprocess.run(['time',*flags,exe],capture_output=True,text=True,
                          env=dict(os.environ,LC_ALL='C'),check=True)
    if darwin:
        peak=int(re.search(r'(\d+)\s+maximum resident set size',result.stderr)[1])
    else:
        peak=int(result.stderr)*1024
    assert peak>0
    return result.stdout,peak


def coverage(rust):
    """Match the two-file assignment to the portable tree and group ledger."""
    import csv
    from pathlib import Path
    group=Path(__file__).resolve().parents[1]
    style=group.parent
    with (style/'GROUPS.tsv').open() as stream:
        assigned=next(r['paths'] for r in csv.DictReader(stream,delimiter='\t')
                      if r['group']==group.name).split(',')
    with (group/'coverage.csv').open() as stream:
        rows=list(csv.DictReader(stream))
    assert sorted(assigned)==sorted(r['rust_path'] for r in rows)
    # A full archive includes the other crate ledgers. A standalone
    # style checkout may only contain this crate's ledgers.
    root=style.parents[1] if style.parents[1].name=='exact3' else style
    hits={path:[] for path in assigned}
    for path in root.rglob('coverage.csv'):
        if not path.is_file(): continue
        for line in path.read_text().splitlines():
            field=line.split(',',1)[0].strip('"')
            if field in hits: hits[field].append(path)
    # The lead publishes a combined ledger. Validate the assignment,
    # status ceiling and count for that rollup separately from ownership.
    aggregate=style/'coverage.csv'
    if aggregate.is_file():
        with aggregate.open() as stream:
            for summary in csv.DictReader(stream):
                key=summary['rust_path']
                if key not in hits: continue
                owner=next(r for r in rows if r['rust_path']==key)
                assert summary['kind']==owner['kind'] and summary['rust_lines']==owner['rust_lines']
                assert int(summary['rung'])<=int(owner['rung'])
                assert summary['status']!='complete' or owner['status']=='complete'
                assert hits[key].count(aggregate)==1
                hits[key].remove(aggregate)
    for row in rows:
        path=row['rust_path']
        assert hits[path]==[group/'coverage.csv'],(path,hits[path])
        assert all((style/k).is_file() for k in row['k_paths'].split())
        n=(rust/path).read_bytes().count(b'\n')
        assert n==int(row['rust_lines']),(path,n,row['rust_lines'])
        if row['kind']=='test': assert row['status']=='replayed'
    return rows


def joined_source(c):
    """Use the lead join with the storage ledger selected by storage/NOTES."""
    import csv
    from pathlib import Path
    import shutil
    import tempfile
    root=Path.cwd()
    with Path('storage/coverage.csv').open() as stream:
        if list(csv.DictReader(stream)):
            return c.production(c.prepare(c.work,{},False))
    with Path('GROUPS.tsv').open() as stream:
        paths=next(r['paths'] for r in csv.DictReader(stream,delimiter='\t')
                   if r['group']=='storage').split(',')
    with Path('coverage.csv').open() as stream:
        table=csv.DictReader(stream)
        storage=[row for row in table if row['rust_path'] in paths]
        assert sorted(row['rust_path'] for row in storage)==sorted(paths)
    # groups.prepare still expects one ledger per group. Materialize
    # only the missing storage rows in a disposable copy for that call.
    with tempfile.TemporaryDirectory(dir=c.work) as tmp:
        dest=Path(tmp)/'style'
        shutil.copytree(root,dest,ignore=shutil.ignore_patterns('.git','__pycache__','target'))
        with (dest/'storage/coverage.csv').open('w',newline='') as stream:
            writer=csv.DictWriter(stream,fieldnames=table.fieldnames)
            writer.writeheader()
            writer.writerows(storage)
        try:
            os.chdir(dest)
            modules=c.prepare(c.work,{},False)
        finally:
            os.chdir(root)
    c.report['setup']['storage_ledger']=dict(source='coverage.csv',rows=len(storage))
    return c.production(modules)


def shared_imports(body,work):
    """Check that the lead's consumer module supplies the exact imports."""
    import hashlib
    import runpy
    from pathlib import Path
    modules=['projection','insets','calculation']
    api=runpy.run_path('shared/vendor.py')['module'](body,modules)
    (work/'api.lsrk').write_text(api)
    sources='\n'.join((Path('environment')/name).read_text() for name in
                      Path('environment/SOURCES.txt').read_text().splitlines())
    imported=set()
    for line in re.findall(r'(?m)^from "api.lsrk" import (.*)$',sources):
        imported.update(name.strip() for name in line.split(','))
    exports=set(re.findall(r'(?m)^pub (?:fn|record) (\w+)',api))
    assert imported<=exports,imported-exports
    required={'ks_style_props_row_projection','ks_env_hooks','ks_env_root_font_readers',
              'ks_env_region_substitution','ks_calc_environment_lookup','ks_calc_substitution'}
    assert required<=imported
    for name in required:
        assert re.search(r'\b'+name+r'\(',sources)
    return dict(modules=modules,imports=sorted(imported),sha256=hashlib.sha256(api.encode()).hexdigest())
