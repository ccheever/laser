"""Recheck the sampled observation survivors on additional Rust vectors."""
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

import join
import sweep

# This helper is imported as a sibling rather than concatenated by order.
if 'overlay_rows' not in sweep.modules:
    sweep.modules.append('overlay_rows')
root=sweep.root
output=sweep.output
proof=output/'mutation-replay.json'
extra=['observe_boundary_vectors.lsrk','observe_guards.lsrk']


def inputs():
    files=[output/(n+'.tsv') for n in ('mutations','ownership-mutations')]
    files.extend(root/'oracle'/name for name in extra+['observe_boundary.rs','retry.py','generated.rs'])
    return {str(p.relative_to(root)):sweep.digest(p.read_bytes()) for p in files}


def capacity(dst):
    # Pilot and wasm32 cannot supply a 4 GiB slice. Reuse the native
    # generator's exact boundary check against the sampled mutation.
    with (output/'ownership-mutations.tsv').open() as f:
        row,=[r for r in csv.DictReader(f,delimiter='\t') if r['file']=='cx_keys.lsrk' and r['result']=='SURVIVED']
    path=dst/'cx_keys.lsrk'
    original=path.read_text()
    change=original.replace('if total>4294967295:', 'if total>=4294967295:')
    assert sweep.digest(change.encode())==row['mutated_sha256']
    code=(root/'oracle/generated.rs').read_text().split('fn join_capacity() {',1)[1].split('\n}',1)[0]
    (dst/'capacity.rs').write_text('include!("abi/capacity.rs");\nfn main() {'+code+'\n}\n')
    for case,source in [('control',original),('fault',change)]:
        path.write_text(source)
        (dst/'capacity.lsrk').write_text(join.join(dst,dst))
        subprocess.run([os.environ['LASER'],'build','capacity.lsrk','--lean','--release',
                        '--emit-abi','abi','--static-lib','libcapacity.a'],cwd=dst,check=True)
        subprocess.run(['rustc','--edition=2024','-O','capacity.rs','-L','.','-lstatic=capacity','-o','trial'],
                       cwd=dst,check=True)
        result=subprocess.run(['./trial'],cwd=dst,capture_output=True,text=True)
        if case=='control':
            assert result.returncode==0,result
        else:
            assert result.returncode!=0 and '(7, 0)' in result.stderr and '(2, 4294967295)' in result.stderr,result
    return row['mutated_sha256']


def repeat():
    # Only replay survivors from this implementation. Never reseed a new
    # sample when adding a test to distinguish the original one.
    with (output/'mutations.tsv').open() as f:
        rows=[row for row in csv.DictReader(f,delimiter='\t') if row['file']=='observe.lsrk']
    src=(root/'observe.lsrk').read_text()
    more='\n'.join((root/'oracle'/v).read_text() for v in extra)
    results={}
    target=Path(os.environ['CARGO_TARGET_DIR'])
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        dst=Path(tmp)
        hashes=sweep.stage(dst)
        assert hashes==json.loads((output/'mutation-inputs.json').read_text())
        def pilot(source):
            (dst/'observe.lsrk').write_text(source)
            (dst/'mutant.lsrk').write_text(join.join(dst,dst)+'\n'+more)
            return subprocess.run([target/'session-pilot/replay'],cwd=dst,text=True,capture_output=True)
        control=pilot(src)
        assert control.returncode==0,control
        for row in rows:
            if row['result']!='SURVIVED':
                continue
            line=int(row['line'])
            at=sum(len(part) for part in src.splitlines(True)[:line-1])
            candidates=[]
            for match in re.finditer(re.escape(row['was']),src.splitlines()[line-1]):
                code=src[:at+match.start()]+row['became']+src[at+match.end():]
                if sweep.digest(code.encode())==row['mutated_sha256']:
                    candidates.append(code)
            assert len(candidates)==1,row
            result=pilot(candidates[0])
            if result.returncode:
                test=re.search(r'(test_cli_\w+):',result.stderr)
                assert test,result
                row['result']='refused'
                results[row['mutated_sha256']]=test[1]
        (dst/'observe.lsrk').write_text(src)
        results[capacity(dst)]='join_capacity'
    for filename in ['mutations.tsv','ownership-mutations.tsv']:
        with (output/filename).open() as f:
            records=list(csv.DictReader(f,delimiter='\t'))
        for row in records:
            if row['mutated_sha256'] in results:
                row['result']='refused'
        with (output/filename).open('w') as f:
            writer=csv.DictWriter(f,fieldnames=sweep.columns,delimiter='\t',lineterminator='\n')
            writer.writeheader()
            writer.writerows(records)
    proof.write_text(json.dumps(dict(inputs=inputs(),refused_on_replay=results,
                                     control=control.stdout.strip()),indent=2,sort_keys=True)+'\n')


def verify():
    receipt=json.loads(proof.read_text())
    assert receipt['inputs']==inputs(),'mutation records or additional vectors changed'
    summary=sweep.verify()
    summary.update(additional_refusals=len(receipt['refused_on_replay']))
    return summary


if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=sweep.target) as temp:
        dst=Path(temp)
        hashes=sweep.stage(dst)
        sweep.run('overlay_rows',dst,hashes)
        sweep.publish(hashes)
    repeat()
