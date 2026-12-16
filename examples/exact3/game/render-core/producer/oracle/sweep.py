"""File-local Wasm replay. Cache only sweeps with the same exact executable inputs."""
from collections import defaultdict
from hashlib import sha256
from pathlib import Path
import json
import os
import re
import shutil
import subprocess

CASES = {
    'adding': ('adding', 'leases'),
    'builder': ('descriptor','steps','step_credit'),
    'pipeline': ('variant','draws','mip','texture'),
    'registrar': ('array','part','texture','check'),
    'rows': ('rows','buckets','rows_refuse_before_publication'),
    'splice': ('splice',),
    'sync': ('check',),
    'changes': ('changes',),
    'time': ('time','plain_globals'),
}

def suffix(path, names):
    test=(path/'oracle/replay.lsrk').read_text()
    tables=defaultdict(list)
    for line in (path/'oracle/vectors.txt').read_text().splitlines():
        tag, _, *words = line.split()
        if tag in names:
            literal=''.join('\\x%02x'%b for w in words for b in int(w).to_bytes(4,'little'))
            tables[tag].append(f'\tif not rc_case_{tag}(b"{literal}"): return false')
    blocks=[]
    for name in names:
        if name not in tables:
            signature='pub fn test_rc_'+name
        else:
            signature='fn rc_case_'+name
        start=test.index(signature+'(')
        blocks.append(test[start:].split('\n\n',1)[0])
        for i in range(0,len(tables[name]),32):
            blocks.extend([f'pub fn test_rc_{name}_{i}() -> bool:', '\tfacets no_gc, fuel',
                           *tables[name][i:i+32], '\treturn true'])
    return '\n'.join(blocks)+'\n'

def run(group,work,staged,refresh):
    import group as generator
    full=generator.source(staged/'producer')
    files=(group/'sources.order').read_text().split()
    assert set(files)=={f+'.lsrk' for f in CASES}
    directory=group/'oracle/sweeps'
    directory.mkdir(exist_ok=True)
    report={}
    for name in files:
        src=(group/name).read_text()
        code=re.sub(r'^from .*','',src,flags=re.M)
        before,after=full.split(code)
        scratch=work/Path(name).stem
        scratch.mkdir()
        (scratch/name).write_text(src)
        (scratch/'before').write_text(before)
        (scratch/'after').write_text(after+'\n'+suffix(group,CASES[Path(name).stem]))
        shutil.copyfile(staged/'oracle/schedule/wasm.js',scratch/'wasm.js')
        cmd=f"""(cat before; sed '/^from /d' {name}; cat after) > tests.lsrk && "$LASER" build tests.lsrk --release --lean --target=wasm32 -o tests.wasm && node wasm.js"""
        h=sha256((cmd+os.environ['K_PIN']).encode())
        for p in [*sorted(scratch.iterdir()), Path(__file__),staged/'oracle/group.py',
                  group/'oracle/vectors.txt', *sorted((staged/'vendor').rglob('*.lsrk'))]:
            h.update(sha256(p.read_bytes()).digest())
        key=h.hexdigest()
        meta=directory/(name+'.json')
        tsv=directory/(name+'.tsv')
        prior=json.loads(meta.read_text()) if meta.exists() else {}
        if prior.get('hash')!=key or not tsv.exists() or prior.get('tsv')!=sha256(tsv.read_bytes()).hexdigest():
            if not refresh: raise ValueError(f'Run ./check.sh sweep for {name}')
            result=subprocess.run(['kmutate',name,'--root','.', '--run',cmd, '--jobs','2','--max','40','--out',str(tsv)],
                           cwd=scratch)
            if result.returncode and not (result.returncode==1 and 'SURVIVED' in tsv.read_text()):
                result.check_returncode()
            meta.write_text(json.dumps(dict(hash=key,tsv=sha256(tsv.read_bytes()).hexdigest(),
                compiler=os.environ['K_PIN'],command=cmd),indent=2)+'\n')
        rows=tsv.read_text().splitlines()[1:]
        assert rows and all(r.split(chr(9))[5] in ("refused","SURVIVED") for r in rows)
        report[name]=dict(tried=len(rows),survived=sum('SURVIVED' in r for r in rows),hash=key)
    return report
