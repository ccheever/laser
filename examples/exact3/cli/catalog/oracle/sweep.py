"""Run kmutate against the committed Wasm comparisons, or check their provenance."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

root=Path(__file__).resolve().parents[2]
oracle=root/'catalog/oracle'
# This adoption edits only the producers of XcliParseFailure.
modules=['types','failures']


def digest():
    h=hashlib.sha256()
    h.update(subprocess.check_output([os.environ['LASER'],'--version']))
    for directory in ['manual','parse','catalog','oracle','vendor']:
        for path in sorted((root/directory).rglob('*')):
            if not path.is_file() or path.name in {'evidence.json','directed.json','bench.json','sweep.json','k-only.json','integration.json','differential.json'}:
                continue
            if path.name in {'seams.json','generated.json','joined.json'}:
                continue
            if path.suffix in {'.lsrk','.py','.mjs','.sh','.bin','.json','.jsonl'} or path.name in {'join.list','imports'}:
                h.update(str(path.relative_to(root)).encode()+b'\0'+hashlib.sha256(path.read_bytes()).digest())
    for name in ['shared.lsrk','GROUPS.tsv','shared/cli_transfers.lsrk']:
        h.update((root/name).read_bytes())
    return h.hexdigest()


def sweep():
    pin=digest()
    result=dict(sha256=pin,compiler=os.environ['LASER_PIN'],files={})
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        stage=Path(tmp)/'cli'
        stage.mkdir()
        for name in ['GROUPS.tsv','shared.lsrk']:
            shutil.copy(root/name,stage)
        (stage/'shared').mkdir()
        shutil.copy(root/'shared/cli_transfers.lsrk',stage/'shared')
        for name in ['catalog','manual','parse','vendor','oracle']:
            shutil.copytree(root/name,stage/name)
        for module in modules:
            src='catalog/'+module+'.lsrk'
            out=Path(tmp)/(module+'.tsv')
            cmd=['kmutate',src,'--root','.','--run','./catalog/check.sh sample',
                 '--seed','7171','--jobs','1','--max','2','--timeout','3600','--out',str(out)]
            print(' '.join(cmd[:-2]),flush=True)
            p=subprocess.run(cmd,cwd=stage)
            assert p.returncode in [0,1] and out.is_file()
            with out.open() as f:
                rows=list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))
            assert rows and all(r['result'] in ('refused','SURVIVED') for r in rows),rows
            result['files'][src]=dict(command=cmd[:-2],rows=rows)
            (Path(os.environ['TMPDIR'])/'catalog-sweep.json').write_text(json.dumps(result,indent=2)+'\n')
    assert pin==digest()
    (oracle/'sweep.json').write_text(json.dumps(result,indent=2)+'\n')


if __name__=='__main__':
    sweep()


def recorded():
    path=oracle/'sweep.json'
    if not path.exists() or json.loads(path.read_text())['sha256']!=digest():
        sweep()
    result=json.loads(path.read_text())
    assert result['sha256']==digest()
    assert sorted(result['files'])==sorted('catalog/'+m+'.lsrk' for m in modules)
    rows=[r for f in result['files'].values() for r in f['rows']]
    assert all(r['result']=='refused' for r in rows),rows
    return dict(sha256=result['sha256'],files=len(modules),tried=len(rows),
                refused=sum(r['result']=='refused' for r in rows),
                survivors=[r for r in rows if r['result']=='SURVIVED'])
