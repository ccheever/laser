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


def measure(exe,work):
    # wait4 reports the usage of this child alone. The units are bytes on
    # Darwin and KiB on Linux. Avoid an external platform-specific timer.
    with (work/'bench.stdout').open('w+') as stream:
        with subprocess.Popen([exe],stdout=stream) as child:
            _,status,usage=os.wait4(child.pid,0)
            child.returncode=os.waitstatus_to_exitcode(status)
            if child.returncode:
                raise subprocess.CalledProcessError(child.returncode,[exe])
        stream.seek(0)
        return stream.read(),usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)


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
    for row in rows:
        path=row['rust_path']
        assert hits[path]==[group/'coverage.csv'],(path,hits[path])
        assert all((style/k).is_file() for k in row['k_paths'].split())
        n=(rust/path).read_bytes().count(b'\n')
        assert n==int(row['rust_lines']),(path,n,row['rust_lines'])
        if row['kind']=='test': assert row['status']=='replayed'
    return rows
