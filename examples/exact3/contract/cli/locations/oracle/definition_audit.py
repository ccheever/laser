"""Check the standalone projection, without rebuilding the parser per mutant."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

unit=Path('queries/definitions.lsrk')
tests=Path('oracle/definitions.lsrk')
manifest=Path('oracle/definition-mutations.json')
report=Path('oracle/definition-mutations.tsv')

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def probe(stage):
    root=Path(os.environ['LOC_LOGS'])
    name=Path.cwd().name
    result=dict(sha256=sha(unit))
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        work=Path(tmp)
        code=unit.read_text()
        if stage=='full':
            (work/'unit.lsrk').write_text(code)
            subprocess.run([os.environ['LASER'],'build','unit.lsrk','--release','--lean','--static-lib','libunit.a'],cwd=work,check=True)
        (work/'defs.lsrk').write_text(code+tests.read_text())
        p=subprocess.run([os.environ['LASER'],'test','defs.lsrk','--json'],cwd=work,stdout=subprocess.PIPE)
        data=json.loads(p.stdout)
        entry,=data['entries']
        assert data['test_report_version']==2 and entry['path']=='defs.lsrk' and not data['fuel_exhausted']
        if entry['status']=='rejected':
            assert p.returncode and any(msg in entry['error'] for msg in
                ("expected exclusive upper bound '..<'", "expected expression; found `+`")),entry
            result['stage']='syntax'
        else:
            assert entry['status']=='complete' and not data['entry_errors']
            test,=entry['tests']
            assert test['name']=='test_cli_loc_definitions' and test['status'] in ('passed','failed')
            assert data['ok']==(not p.returncode)==(test['status']=='passed')
            result['stage']=stage
        result['exit']=p.returncode
        (root/(name+'.json')).write_text(json.dumps(result))
        return p.returncode

def check(existing=None):
    tool=shutil.which('kmutate')
    env=os.environ
    target=Path(env['CARGO_TARGET_DIR']).resolve()/'locations'
    cmd='if [ -n "${LOC_SHELL_ENV:-}" ]; then . "$LOC_SHELL_ENV"; fi; exec python3 oracle/definition_audit.py '
    flags=['--root','.','--max','40','--jobs','2','--seed','1','--fast',cmd+'fast','--run',cmd+'full']
    inputs=dict(compiler_pin=env['K_PIN'],compiler=sha(env['LASER']),lean=sha(env['LASER_LEAN_CHECK']),
                kmutate=sha(tool),script=sha(__file__),source=sha(unit),tests=sha(tests),flags=flags)
    data=json.loads(manifest.read_text()) if manifest.exists() else {}
    if data.get('inputs')!=inputs:
        root=existing
        if root is None:
            root=Path(tempfile.mkdtemp(dir=target,prefix='definitions-'))
            print('Projection mutation logs',root,flush=True)
            p=subprocess.run([tool,unit,*flags,'--out',root/'results.tsv'],env=dict(env,LOC_LOGS=str(root),TMPDIR=str(target)))
            if p.returncode not in (0,1): p.check_returncode()
        samples=list(csv.DictReader((root/'results.tsv').read_text().splitlines(),delimiter='\t'))
        assert len(samples)==40
        notes=[json.loads((root/f'm{i}.json').read_text()) for i in range(len(samples))]
        # Identify the exact replacement even on lines with multiple '+' sites.
        import random,runpy
        s=unit.read_text()
        faults=runpy.run_path(tool)['faults'](s)
        rng=random.Random(1)
        picked=[]
        for priority in (1,2,3):
            group=[x for x in faults if x[0]==priority]
            rng.shuffle(group)
            picked.extend(group)
        for row,(i,(_,a,b,v)) in zip(samples,sorted(enumerate(picked[:40]),key=lambda item:s.count('\n',0,item[1][1]))):
            rec=notes[i]
            assert rec['sha256']==hashlib.sha256((s[:a]+v+s[b:]).encode()).hexdigest()
            assert int(row['line'])==s.count('\n',0,a)+1
            assert row['result']=='refused' and rec['exit'],row
            row.update(rec)
        with report.open('w') as stream:
            writer=csv.DictWriter(stream,fieldnames=list(samples[0]),delimiter='\t',lineterminator='\n')
            writer.writeheader()
            writer.writerows(samples)
        data=dict(inputs=inputs,report=sha(report),sampled=len(samples),refused=sum(bool(r['exit']) for r in samples),
                  syntax_rejections=sum(r['stage']=='syntax' for r in samples))
        manifest.write_text(json.dumps(data,indent=2)+'\n')
    assert data['report']==sha(report)
    path=Path(env.get('LOC_EVIDENCE','evidence.json'))
    info=json.loads(path.read_text())
    assert info['compiler_pin']==env['K_PIN']
    info['definition_audit']=dict(file=str(unit),manifest=str(manifest),sha256=sha(manifest),
        sampled=data['sampled'],refused=data['refused'],syntax_rejections=data['syntax_rejections'])
    path.write_text(json.dumps(info,indent=2)+'\n')
    print(info['definition_audit'])

if __name__=='__main__':
    if len(sys.argv)>1:
        sys.exit(probe(sys.argv[1]))
    check()
