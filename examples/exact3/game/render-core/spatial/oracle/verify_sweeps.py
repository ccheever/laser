"""Validate mutation reports and recheck survivors against extra edge cases."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

import sweep
from test_report import OPTIONS, validate

group = Path.cwd()
oracle = group/'oracle'
laser = os.environ['LASER']
work = Path(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR'],prefix='spatial_edges.'))
os.environ.update(TMPDIR=str(work))
print('Edge tests in', work, flush=True)


def run(text, fault=False):
    (work/'edges.lsrk').write_text(text+'\n'+(oracle/'edges.lsrk').read_text())
    p = subprocess.run([laser,'test','edges.lsrk',*OPTIONS], cwd=work, text=True,
                       stdout=subprocess.PIPE)
    assert p.returncode==int(fault), p.stdout[-600:]
    return validate(p.stdout, 'edges.lsrk',mutation=fault)


def boundary(text, name, fault=False):
    import shutil
    trial=Path(tempfile.mkdtemp(dir=work))
    (trial/'unit.lsrk').write_text(text)
    shutil.copyfile(oracle/name,trial/name)
    subprocess.run([laser,'build','unit.lsrk','--release','--lean','--emit-abi','abi',
                    '--static-lib','libunit.a'],cwd=trial,check=True,stdout=subprocess.DEVNULL)
    subprocess.run(['rustc','--edition=2021','-O',name,'-Lnative=.',
                    '-lstatic=unit','-o','boundary'],cwd=trial,check=True)
    p=subprocess.run(['./boundary'],cwd=trial,text=True,stderr=subprocess.PIPE)
    assert (p.returncode!=0)==fault,p.stderr[-600:]
    if fault: assert 'panicked' in p.stderr


def mutation(text, entry):
    lines = text.splitlines(keepends=True)
    i = int(entry['line'])-1
    old, new = entry['was'],entry['became']
    assert lines[i].strip()==entry['source']
    # The sweep reports a line and operator. Replay all occurrences if
    # the same comparison occurs twice on that line.
    for match in re.finditer(re.escape(old),lines[i]):
        change = lines[i][:match.start()]+new+lines[i][match.end():]
        yield ''.join(lines[:i]+[change]+lines[i+1:])


if __name__=='__main__':
    import linked
    raw = linked.supplied(sweep.text())
    count = run(raw)
    if "edges" in sys.argv: sys.exit(0)
    subprocess.run([laser,'build','edges.lsrk','--release','--lean','--target=wasm32',
                    '-o','tests.wasm'], cwd=work,check=True,stdout=subprocess.DEVNULL)
    wasm=int(subprocess.check_output(['node',group.parent/'oracle/schedule/wasm.js'],cwd=work))
    assert wasm==count
    stats = {}
    checks={'bands.lsrk':'full_rows.rs','planes.lsrk':'full_planes.rs','arrivals.lsrk':'full_arrivals.rs'}
    for test in checks.values(): boundary(raw,test)
    seen=set()
    summary=['file\tline\twas\tbecame\tresult\treason']
    with Path('mutation-survivors.tsv').open() as f:
        reasons={(Path(row['file']).name,row['line'],row['was'],row['became']):row['reason']
                 for row in csv.DictReader(f,delimiter='\t') if row['reason'].strip()}
    for name in Path('sources.order').read_text().split():
        report = oracle/'sweeps'/(name+'.tsv')
        if not report.exists() and 'preview' in sys.argv: continue
        with report.open() as f:
            faults = list(csv.DictReader(f, delimiter='\t'))
        assert faults and all(r['result'] in ('refused','SURVIVED') for r in faults)
        original = Path(name).read_text()
        unit = re.sub(r'^from .*','',original,flags=re.M)
        assert raw.count(unit)==1
        survived = [r for r in faults if r['result']=='SURVIVED']
        justified=0
        for entry in survived:
            match=(name,entry['line'],entry['was'],entry['became'])
            if match in reasons:
                seen.add(match)
                justified+=1
                continue
            print(name, entry, flush=True)
            variants=list(mutation(original,entry))
            assert variants
            for v in variants:
                changed=raw.replace(unit,re.sub(r'^from .*','',v,flags=re.M))
                if name in checks: boundary(changed,checks[name],True)
                else: run(changed,True)
        for r in faults:
            key=(name,r['line'],r['was'],r['became'])
            same=r['result']=='SURVIVED' and key in reasons
            summary.append('\t'.join(('spatial/'+name,*key[1:],
                                     'SURVIVED' if same else 'refused',reasons[key] if same else '-')))
        stats[name] = dict(seeded=len(faults),edge_rechecks=len(survived)-justified,equivalent=justified)
    if 'preview' not in sys.argv:
        assert reasons.keys()==seen
        (oracle/'kmutate.tsv').write_text('\n'.join(summary)+'\n')
        path = Path('evidence.json')
        info=json.loads(path.read_text())
        assert info['source_sha256']==hashlib.sha256(raw.encode()).hexdigest()
        info['rungs']['2'].update(sweeps=stats,full_rows=list(checks.values()),extra_edges=count,extra_edges_wasm=wasm,
            sweep_commands=['python3 oracle/samples.py','python3 oracle/verify_sweeps.py'])
        path.write_text(json.dumps(info,indent=2)+'\n')
