"""Select the full declaration closure for the macOS controller and mutate it."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, 'oracle')
import mac
import stage


def prepare(w):
    oracle = Path('release/oracle')
    with tempfile.TemporaryDirectory(dir=w) as tmp:
        joined = Path(tmp)
        body = stage.stage(joined)
        raw = Path('release/macos.lsrk').read_text()
        assert body.count(raw) == 1
        body = body.replace(raw, '')
        matches = list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum|owner) (\w+)', body, re.M))
        defs = {m[1]:body[m.start():matches[i+1].start() if i+1<len(matches) else len(body)]
                for i,m in enumerate(matches)}
        words = set(re.findall(r'\w+', raw))
        active = words & defs.keys()
        used = set()
        while active:
            key = active.pop()
            used.add(key)
            words.update(re.findall(r'\w+', defs[key]))
            active |= (words & defs.keys()) - used
        headers = []
        for file, names in re.findall(r'^from "([^"]+)" import (.*)',body,re.M):
            keep = [name for name in names.split(', ') if name in words]
            if keep:
                if file == "sign_bundle.lsrk": keep.insert(0,"XcliSignBundle")
                headers.append(f'from "{file}" import ' + ', '.join(keep))
                shutil.copy(joined / file, w)
        for file in Path('vendor/base').glob('*.lsrk'):
            shutil.copy(file, w)
        prefix = '\n'.join(headers) + '\n' + '\n'.join(src for key,src in defs.items() if key in used)
        (w / 'prefix').write_text(prefix)
    (w / 'vectors').write_text(mac.replay(oracle))
    shutil.copy('release/macos.lsrk',w)
    digest=hashlib.sha256(os.environ['K_PIN'].encode())
    for p in sorted(w.iterdir())+[oracle / f for f in ('mac.py','mac.jsonl','mac_vectors.lsrk','mac_sweep.py')]:
        digest.update(p.name.encode()+b'\0'+p.read_bytes())
    return digest.hexdigest()


def sweep():
    root=Path('release').resolve()
    result=root/'macos-mutations.tsv'
    cache=root/'macos-sweep.json'
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        w=Path(tmp)
        digest=prepare(w)
        if not cache.exists() or json.loads(cache.read_text())['sha256']!=digest:
            command=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
                     'cat prefix macos.lsrk vectors > check.lsrk && '
                     '"$LASER" test check.lsrk --pilot-fuel 200000000 --json')
            run=subprocess.run(['kmutate','macos.lsrk','--root','.','--run',command,
                            '--max','40','--jobs','1','--out',result],cwd=w)
            with result.open() as f:
                rows=list(csv.DictReader(f,delimiter='\t'))
            with (root/'mutation-survivors.tsv').open() as f:
                reasons=list(csv.DictReader(f,delimiter='\t'))
            signature=lambda row:tuple(row[k] for k in ('file','line','was','became'))
            survivors=[signature(row) for row in rows if row['result']=='SURVIVED']
            assert run.returncode==int(bool(survivors))
            assert rows and all(row['result'] in ('refused','SURVIVED') for row in rows)
            assert survivors==[signature(row) for row in reasons if row['file']=='macos.lsrk' and row['reason']], survivors
            cache.write_text(json.dumps(dict(sha256=digest,command=command,
                                             compiler=os.environ['K_PIN']),indent=2)+'\n')
    return json.loads(cache.read_text())


if __name__=='__main__':
    print(sweep())
