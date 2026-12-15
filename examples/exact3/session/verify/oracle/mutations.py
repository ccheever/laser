"""Replay mutations inside kmutate's own copy. Validate the runner as well as the exit status."""
import collections
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import shutil


def run_wasm(src, work):
    dst = work/'fault.wasm'
    r = subprocess.run([os.environ['LASER'], 'build', src, '--target=wasm32', '--dev',
                        '--lean', '-o', dst, '--json'], capture_output=True, text=True)
    if r.returncode:
        # Infrastructure failures cannot serve as mutation evidence.
        if r.returncode < 0 or not any(s in r.stderr+r.stdout for s in ('LSR','error[','K:',': K line ','failed to verify')):
            raise RuntimeError(r.stderr+r.stdout)
        return 'compiler'
    built = json.loads(r.stdout)
    assert built['ok'] and built['verification_mode']=='lean4'
    r = subprocess.run(['node',Path(__file__).with_name('wasm.js'),dst], capture_output=True, text=True,timeout=60)
    if r.returncode:
        if 'vfy_' not in r.stderr and 'RuntimeError:' not in r.stderr:
            raise RuntimeError(r.stderr)
        return 'replay'
    assert int(r.stdout)>0
    return 'passed'


def one(group):
    copy = Path(os.environ['KMUTATE_ROOT'])
    assert copy.resolve()==Path.cwd()
    report = Path(os.environ['VFY_REPORT'])/copy.name
    with tempfile.TemporaryDirectory() as tmp:
        work=Path(tmp)
        try:
            tests=work/'cases.lsrk'
            name, before, after = json.loads(Path('template.json').read_text())
            tests.write_text(before+Path(name).read_text().expandtabs(2).rstrip('\n')+after)
            outcome=run_wasm(tests,work)
        except Exception as e:
            report.write_text('error '+repr(e))
            raise
    report.write_text(outcome)
    return int(outcome!='passed')


def sweep(work,selected):
    from replay import groups, join
    results={}
    files={name:Path(group[-1]) for name,group in groups.items()}
    assert set(files.values())==set(Path('.').glob('*.lsrk'))
    root=work/'mutations'
    root.mkdir(exist_ok=True)
    for group in selected:
        path=files[group]
        folder=root/group
        folder.mkdir()
        out=folder/'samples.tsv'
        # Stage just the K file and its complete replay context. Each
        # kmutate copy contains the dependency prefix, generated Rust
        # assertions, private tests and the runner. No lookup in the
        # original checkout occurs when testing a fault.
        stage=folder/'crate'
        stage.mkdir()
        join(folder/'verifier.lsrk',folder/'replay.lsrk',group)
        raw=path.read_text().expandtabs(2).rstrip('\n')
        joined=(folder/'replay.lsrk').read_text()
        assert joined.count(raw)==1
        before, after=joined.split(raw)
        (stage/'template.json').write_text(json.dumps([path.name,before,after]))
        for src in (path,Path(__file__),Path('oracle/wasm.js')):
            shutil.copyfile(src,stage/src.name)
        runner='exec python3 mutations.py one '+group
        if os.environ.get('VFY_SHELL_ENV'):
            runner='. "$VFY_SHELL_ENV" && '+runner
        command=['kmutate',str(stage/path.name),'--root',str(stage), '--run',runner,
                 '--jobs','2','--seed','1','--max',str(44 if group=='canonical' else 40),
                 '--out',str(out)]
        print('Testing mutations in',path,flush=True)
        r=subprocess.run(command,env=dict(os.environ,VFY_REPORT=str(folder)))
        with out.open() as stream:
            rows=list(csv.DictReader(stream,delimiter='\t'))
        assert rows and (folder/'base').read_text()=='passed'
        counts=collections.Counter((folder/f'm{i}').read_text() for i in range(len(rows)))
        assert counts.keys() <= {'compiler','replay','passed'},counts
        assert counts['passed']==sum(row['result']=='SURVIVED' for row in rows)
        assert all(row['result'] in ('refused','SURVIVED') for row in rows)
        assert r.returncode==int(bool(counts['passed']))
        results[group]=dict(file=str(path),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                            refused=counts['compiler']+counts['replay'],by=dict(counts))
        (root/'progress.json').write_text(json.dumps(results,indent=2)+'\n')
    return results


def scroll_fault(work):
    from replay import join
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        folder=Path(tmp)
        tests=folder/'scroll.lsrk'
        join(folder/'walk.lsrk',tests,'walk')
        clean=tests.read_text()
        assert clean.count('j[10]=i-presses')==1
        assert run_wasm(tests,folder)=='passed'
        tests.write_text(clean.replace('j[10]=i-presses','j[10]=presses-i'))
        assert run_wasm(tests,folder)=='replay'
        return 'replay'


if __name__=='__main__':
    if sys.argv[1]=='one':
        sys.exit(one(sys.argv[2]))
    from replay import groups
    work=Path(sys.argv[1]).resolve()
    result=sweep(work,sys.argv[2:] or list(groups))
    survivors=[g for g,r in result.items() if r['by'].get('passed')]
    if survivors:
        sys.exit('Unresolved survivors in '+', '.join(survivors))
    (work/'mutations.json').write_text(json.dumps(result,indent=2)+'\n')
