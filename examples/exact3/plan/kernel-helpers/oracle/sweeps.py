"""Recorded kmutate sweeps and what each was computed on.

mutation-sweeps.tsv has one line per implementation file: the file, the
compiler pin the sweep ran under, the SHA-256 of the file's K text, and
the SHA-256 of the probe program the sweep's fast stage builds (the
file's K and every K it joins, the vectors and private tests that reach
it), or '-' for a sweep recorded before probe hashes were kept.

  sweeps.py record FILE PIN   write FILE's line from the current tree
  sweeps.py verify            fail when a file's K text, or its probe
                              where one is recorded, differs from the
                              tree: that file's sweep is stale
"""
import hashlib, sys, os
from pathlib import Path
os.environ.setdefault('TMPDIR', str(Path.cwd()))
sys.path.insert(0,'oracle')

TABLE=Path('mutation-sweeps.tsv')
HEAD='file\tpin\tk_sha256\tprobe_sha256'

def sha(text):
    return hashlib.sha256(text.encode()).hexdigest()

def files():
    return sorted(p.name for p in Path('.').glob('*.lsrk') if p.name!='probe.lsrk')

def probe_hash(name):
    # Joined as on x86-64, where the sweeps ran, so the hash names the
    # same probe on every host (the colour tie file differs by machine).
    from probe import program
    return sha(program(Path(name).stem,'x86_64')[1])

def read():
    lines=TABLE.read_text().splitlines()
    assert lines[0]==HEAD,lines[0]
    return {l.split('\t')[0]:l.split('\t') for l in lines[1:]}

if __name__=='__main__':
    if sys.argv[1]=='record':
        name,pin=sys.argv[2],sys.argv[3]
        rows=read()
        rows[name]=[name,pin,sha(Path(name).read_text()),probe_hash(name)]
        TABLE.write_text('\n'.join([HEAD]+['\t'.join(rows[k]) for k in sorted(rows)])+'\n')
    elif sys.argv[1]=='verify':
        rows=read()
        assert sorted(rows)==files(),(sorted(rows),files())
        stale=[]
        for name,(_,pin,k,probe) in sorted(rows.items()):
            if sha(Path(name).read_text())!=k or probe!='-' and probe_hash(name)!=probe:
                stale.append(name)
        if stale: raise SystemExit(f'Mutation sweeps are stale for {stale}: sweep them again and record them')
        print('Mutation sweeps match the tree for',len(rows),'files')
