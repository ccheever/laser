"""Reseed faults in private copies. Preserve historical manifests as identities only."""
import csv, hashlib, os, re, subprocess, tempfile
from pathlib import Path as P

def implementations():
    for path in sorted(P('.').glob('*.lsrk')):
        if path.name=='input_records.lsrk':
            assert not re.search(r'\b(fn|owner|const)\b',path.read_text())
        else:
            yield path

def rows(path):
    with path.open() as stream:
        return list(csv.DictReader(stream,delimiter='\t'))

def identity(row):
    return tuple(row[k] for k in ('file','line','class','was','became','source'))

def replay(file,refresh=False):
    manifest=P('oracle/sweeps',file.stem+'.tsv')
    pin=re.search(r'git=([0-9a-f]{40})',manifest.with_suffix('.pin').read_text())[1]
    expected=rows(manifest)
    assert len(expected)==40
    print('replaying',file,flush=True)
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
        path=P(d)/manifest.name
        env=dict(os.environ,CE_HOME=str(P('..').resolve()),CE_SOURCE=file.name,CE_FAULTS=d)
        cmd=['kmutate',file,'--timeout','180','--root','.','--run','./check.sh mutate','--out',path]
        subprocess.run(cmd,env=env,check=True)
        fresh=rows(path)
        # Only the malformed '..<=' loop token and a removed call of a function
        # parameter (LSR0105) are compile refusals.
        # All other mutations must reach a completed failing K test.
        survivors=[r for r in fresh if r['result']!='refused']
        if survivors:
            print('unresolved',survivors,flush=True)
            raise AssertionError(survivors)
        error=P(d)/'error.txt'
        if error.exists(): raise RuntimeError(f'{file}: {error.read_text()}')
        failures=list(P(d).glob('*.failed'))
        syntax=len(list(P(d).glob('*.syntax')))
        assert syntax+len(failures)==len(fresh),(file,len(failures),syntax,len(fresh))
        if not refresh: assert list(map(identity,expected))==list(map(identity,fresh)),file
        assert len(fresh)==40
        refused=sum(r['result']=='refused' for r in fresh)
        assert refused==len(fresh),[r for r in fresh if r['result']!='refused']
        if refresh:
            manifest.write_bytes(path.read_bytes())
            version=subprocess.check_output([os.environ['LASER'],'--version'],text=True)
            manifest.with_suffix('.pin').write_text(version)
            pin=os.environ['K_PIN']
        return dict(manifest_pin=pin,compiler=os.environ['K_PIN'],seeded=len(fresh),
                    test_failures=len(failures),compile_rejected=syntax,refused=refused,survived=len(fresh)-refused,command=' '.join(map(str,cmd[:-2])),
                    manifest_sha256=hashlib.sha256(manifest.read_bytes()).hexdigest())
