"""Seed faults in each implementation before joining the runtime and vectors."""
import csv, hashlib, json, os, shutil
from group_runner import evidence, failures, run, repo, work

def audit():
    folder=work/'audit'
    folder.mkdir(exist_ok=True)
    modules=(repo/'order').read_text().split()
    inputs=['shared','text','context','workspace_policy','diagnostics']
    for name in inputs:
        shutil.copyfile(work/(name+'.lsrk'),folder/(name+'.lsrk'))
    replay=(work/'replay.lsrk').read_text()
    for name in modules:
        body=(repo/(name+'.lsrk')).read_text()
        assert body in replay or body.startswith('from ')
        stripped='\n'.join(line for line in body.splitlines() if not line.startswith('from "'))
        assert replay.count(stripped)==1
        replay=replay.replace(stripped,'@@'+name+'@@')
        (folder/(name+'.lsrk')).write_text(body)
    (folder/'template.txt').write_text(replay)
    (folder/'join.py').write_text('''from pathlib import Path
root=Path('template.txt').read_text()
for name in '''+repr(modules)+''':
    body=Path(name+'.lsrk').read_text()
    source='\\n'.join(line for line in body.splitlines() if not line.startswith('from "'))
    root=root.replace('@@'+name+'@@',source)
Path('test.lsrk').write_text(root)
''')
    run_cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 join.py && exec "$LASER" test test.lsrk'
    digest=hashlib.sha256(evidence['compiler_pin'].encode())
    for path in sorted(folder.iterdir()):
        if path.is_file(): digest.update(path.read_bytes())
    for name in modules:
        path=work/(name+'-audit.tsv')
        cache=path.with_suffix('.json')
        args=['kmutate',name+'.lsrk','--root','.', '--jobs','2','--max','2','--seed','1','--timeout','300','--out',path,'--run',run_cmd]
        key=digest.copy()
        key.update(str(args).encode())
        if cache.exists() and json.loads(cache.read_text())['hash']==key.hexdigest():
            step=json.loads(cache.read_text())['entry']
            evidence['rungs']['2'].append(step)
        else:
            run(2,'audit_'+name,args,cwd=folder,exits=(0,1))
            step=evidence['rungs']['2'][-1]
            rows=list(csv.DictReader(path.open(),delimiter='\t'))
            assert rows
            step.update(hash=key.hexdigest(),mutations=rows)
            cache.write_text(json.dumps(dict(hash=key.hexdigest(),entry=step)))
        survivors = [r for r in step['mutations'] if r['result']!='refused']
        with (repo/'mutation-survivors.tsv').open() as f:
            listed = [r for r in csv.DictReader(f,delimiter='\t') if r['file']==name+'.lsrk']
        def key_fields(r):
            return (r['file'],r['line'],r['was'],r['became'])
        if (sorted(map(key_fields,survivors))!=sorted(map(key_fields,listed))
            or any(r['result']!='SURVIVED' or r['was']!=r['became'] for r in survivors)):
            failures.append('audit_'+name)
        print(name,step['mutations'],flush=True)

if __name__=='__main__':audit()
